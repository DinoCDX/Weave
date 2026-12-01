mod codec;

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;

use codec::{CHUNK, CodecError, Reader, Writer, crc32, fnv1a};
use weave_heart::{
    Component, DecodeError, FieldSchema, ObjectHandle, ObjectId, PlatformOverride, Runtime,
    SpawnError, Transform, Value,
};

mod apply;
mod decode;
mod encode;
mod format;
mod registry;
mod values;
use apply::*;
use decode::*;
use encode::*;
pub use format::*;
pub use registry::*;
use values::*;

type Saver = fn(&Runtime, ObjectHandle) -> Option<Vec<(&'static str, Value)>>;

type Applier = Box<dyn FnOnce(&mut Runtime, ObjectHandle) -> bool>;

type Decoder = fn(&[(&str, Value)]) -> Result<Applier, SceneError>;

type Remover = fn(&mut Runtime, ObjectHandle) -> bool;

pub fn save_scene(runtime: &Runtime, registry: &SceneRegistry) -> Result<Vec<u8>, SceneError> {
    let roots: Vec<ObjectHandle> = runtime.world().roots().collect();
    encode(runtime, registry, roots, SCENE_MAGIC, None)
}

pub fn save_object(
    runtime: &Runtime,
    registry: &SceneRegistry,
    root: ObjectHandle,
) -> Result<Vec<u8>, SceneError> {
    encode(runtime, registry, vec![root], OBJECT_MAGIC, None)
}

pub fn load_scene(
    bytes: &[u8],
    registry: &SceneRegistry,
    runtime: &mut Runtime,
) -> Result<Vec<ObjectHandle>, SceneError> {
    let (nodes, groups) = load_nodes(bytes, SCENE_MAGIC, "scene", registry)?;
    let prepared = validate_and_decode(nodes, &groups, registry, runtime, true, None)?;
    apply(prepared, &groups, runtime, true, None)
}

pub fn instantiate_object(
    bytes: &[u8],
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
) -> Result<ObjectHandle, SceneError> {
    instantiate_object_with(bytes, registry, runtime, parent, &[])
}

pub fn instantiate_object_with(
    bytes: &[u8],
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
    overrides: &[Override],
) -> Result<ObjectHandle, SceneError> {
    let (mut nodes, groups) = load_nodes(bytes, OBJECT_MAGIC, "object", registry)?;
    if nodes.iter().filter(|n| n.parent.is_none()).count() != 1 {
        return Err(SceneError::Unsupported(
            "an object file holds exactly one root object".to_owned(),
        ));
    }
    apply_overrides(&mut nodes, registry, overrides)?;
    let prepared = validate_and_decode(nodes, &groups, registry, runtime, false, parent)?;
    let roots = apply(prepared, &groups, runtime, false, parent)?;
    Ok(roots[0])
}

pub fn instantiate_object_named(
    bytes: &[u8],
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
    name: &str,
) -> Result<ObjectHandle, SceneError> {
    let (mut nodes, groups) = load_nodes(bytes, OBJECT_MAGIC, "object", registry)?;
    let roots: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.parent.is_none())
        .map(|(i, _)| i)
        .collect();
    let [root] = roots.as_slice() else {
        return Err(SceneError::Unsupported(
            "an object file holds exactly one root object".to_owned(),
        ));
    };
    nodes[*root].name = name.to_owned();
    let prepared = validate_and_decode(nodes, &groups, registry, runtime, false, parent)?;
    let roots = apply(prepared, &groups, runtime, false, parent)?;
    Ok(roots[0])
}

pub fn instantiate_object_unique(
    bytes: &[u8],
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
) -> Result<ObjectHandle, SceneError> {
    let (nodes, _) = load_nodes(bytes, OBJECT_MAGIC, "object", registry)?;
    let root = nodes.iter().find(|n| n.parent.is_none()).ok_or_else(|| {
        SceneError::Unsupported("an object file holds one root object".to_owned())
    })?;
    let wanted = root.name.clone();
    let taken = |name: &str| -> bool {
        let world = runtime.world();
        match parent {
            Some(p) => world
                .children(p)
                .into_iter()
                .flatten()
                .any(|c| world.name(c).is_some_and(|n| n.as_ref() == name)),
            None => world
                .roots()
                .any(|c| world.name(c).is_some_and(|n| n.as_ref() == name)),
        }
    };
    let name = if !taken(&wanted) {
        wanted
    } else {
        let mut n = 2u32;
        loop {
            let candidate = format!("{wanted} {n}");
            if !taken(&candidate) {
                break candidate;
            }
            n += 1;
        }
    };
    instantiate_object_named(bytes, registry, runtime, parent, &name)
}

pub fn restore_object(
    bytes: &[u8],
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
) -> Result<ObjectHandle, SceneError> {
    let (nodes, groups) = load_nodes(bytes, OBJECT_MAGIC, "object", registry)?;
    let prepared = validate_and_decode(nodes, &groups, registry, runtime, true, parent)?;
    let roots = apply(prepared, &groups, runtime, true, parent)?;
    Ok(roots[0])
}

fn check_extension(path: &Path, expected: &'static str) -> Result<(), SceneError> {
    if path.extension().and_then(|e| e.to_str()) == Some(expected) {
        Ok(())
    } else {
        Err(SceneError::Extension {
            path: path.display().to_string(),
            expected,
        })
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), SceneError> {
    let temp = path.with_file_name(format!(
        "{}.tmp",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("file")
    ));
    std::fs::write(&temp, bytes).map_err(|e| SceneError::Io(e.to_string()))?;
    std::fs::rename(&temp, path).map_err(|e| SceneError::Io(e.to_string()))
}

pub fn write_scene_file(
    path: &Path,
    runtime: &Runtime,
    registry: &SceneRegistry,
) -> Result<(), SceneError> {
    check_extension(path, SCENE_EXTENSION)?;
    write_atomic(path, &save_scene(runtime, registry)?)
}

pub fn read_scene_file(
    path: &Path,
    registry: &SceneRegistry,
    runtime: &mut Runtime,
) -> Result<Vec<ObjectHandle>, SceneError> {
    check_extension(path, SCENE_EXTENSION)?;
    let bytes = std::fs::read(path).map_err(|e| SceneError::Io(e.to_string()))?;
    load_scene(&bytes, registry, runtime)
}

pub fn write_object_file(
    path: &Path,
    runtime: &Runtime,
    registry: &SceneRegistry,
    root: ObjectHandle,
) -> Result<(), SceneError> {
    check_extension(path, OBJECT_EXTENSION)?;
    write_atomic(path, &save_object(runtime, registry, root)?)
}

pub fn read_object_file(
    path: &Path,
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
) -> Result<ObjectHandle, SceneError> {
    read_object_file_with(path, registry, runtime, parent, &[])
}

pub fn read_object_file_unique(
    path: &Path,
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
) -> Result<ObjectHandle, SceneError> {
    check_extension(path, OBJECT_EXTENSION)?;
    let bytes = std::fs::read(path).map_err(|e| SceneError::Io(e.to_string()))?;
    instantiate_object_unique(&bytes, registry, runtime, parent)
}

pub fn read_object_file_with(
    path: &Path,
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
    overrides: &[Override],
) -> Result<ObjectHandle, SceneError> {
    check_extension(path, OBJECT_EXTENSION)?;
    let bytes = std::fs::read(path).map_err(|e| SceneError::Io(e.to_string()))?;
    instantiate_object_with(&bytes, registry, runtime, parent, overrides)
}

#[cfg(test)]
mod tests;
