mod codec;

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;

use codec::{CHUNK, CodecError, Reader, Writer, crc32, fnv1a};
use weave_heart::{
    Component, DecodeError, FieldSchema, ObjectHandle, ObjectId, PlatformOverride, Runtime,
    SpawnError, Transform, Value,
};

pub const SCENE_EXTENSION: &str = "wsc";
pub const OBJECT_EXTENSION: &str = "wobj";
const SCENE_MAGIC: [u8; 4] = *b"WSCN";
const OBJECT_MAGIC: [u8; 4] = *b"WOBJ";
const FORMAT_VERSION: u16 = 2;
const ALGORITHM_NONE: u8 = 0;
const FLAG_CHUNK_CRC: u8 = 1;
const HEADER_LEN: usize = 16;
const SECTION_SCHEMAS: u64 = 1;
const SECTION_STRINGS: u64 = 2;
const SECTION_OBJECTS: u64 = 3;
const SECTION_NAMES: [(u64, &str); 3] = [
    (SECTION_SCHEMAS, "schemas"),
    (SECTION_STRINGS, "strings"),
    (SECTION_OBJECTS, "objects"),
];
const RESERVED_NAMES: [&str; 4] = ["Name", "Transform", "IdTag", "ParentLink"];

#[derive(Debug, Clone, PartialEq)]
pub enum SceneError {
    Magic {
        expected: &'static str,
        found: [u8; 4],
    },
    Version(u16),
    Unsupported(String),
    Checksum {
        section: &'static str,
        chunk: usize,
    },
    Format {
        section: &'static str,
        offset: usize,
        reason: String,
    },
    UnknownComponent {
        at: usize,
        name: String,
    },
    UnknownScript {
        at: usize,
        name: String,
    },
    SchemaChanged {
        name: String,
        expected: u64,
        found: u64,
    },
    Decode {
        name: String,
        reason: String,
    },
    World {
        at: usize,
        reason: String,
    },
    UnnamedScript {
        object: String,
    },
    Duplicate(String),
    Reserved(String),
    Override {
        path: String,
        reason: String,
    },
    Extension {
        path: String,
        expected: &'static str,
    },
    Io(String),
}

impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Magic { expected, found } => write!(
                f,
                "not a {expected} file: the first bytes are {:02x?}",
                found
            ),
            Self::Version(version) => write!(f, "format version {version} is not supported"),
            Self::Unsupported(reason) => write!(f, "unsupported: {reason}"),
            Self::Checksum { section, chunk } => {
                write!(
                    f,
                    "the {section} section fails its checksum in chunk {chunk}"
                )
            }
            Self::Format {
                section,
                offset,
                reason,
            } => {
                write!(
                    f,
                    "the {section} section is malformed at byte {offset}: {reason}"
                )
            }
            Self::UnknownComponent { at, name } => {
                write!(f, "object #{at}: no registered component named {name:?}")
            }
            Self::UnknownScript { at, name } => {
                write!(f, "object #{at}: no registered script named {name:?}")
            }
            Self::SchemaChanged {
                name,
                expected,
                found,
            } => write!(
                f,
                "component {name:?} has schema {found:016x} in the file but {expected:016x} in the build"
            ),
            Self::Decode { name, reason } => {
                write!(f, "component {name:?} did not decode: {reason}")
            }
            Self::World { at, reason } if *at > 0 => write!(f, "object #{at}: {reason}"),
            Self::World { reason, .. } => write!(f, "{reason}"),
            Self::UnnamedScript { object } => write!(
                f,
                "object {object:?} has a script attached by type, not by registered name, so it cannot be saved"
            ),
            Self::Duplicate(name) => write!(f, "component {name:?} is registered twice"),
            Self::Reserved(name) => write!(
                f,
                "component {name:?} is reserved by the engine and cannot be stored in scenes"
            ),
            Self::Override { path, reason } => write!(f, "override on {path:?}: {reason}"),
            Self::Extension { path, expected } => write!(f, "{path:?} must end in .{expected}"),
            Self::Io(reason) => write!(f, "file error: {reason}"),
        }
    }
}

impl std::error::Error for SceneError {}

fn format_error(section: &'static str, error: CodecError) -> SceneError {
    SceneError::Format {
        section,
        offset: error.offset,
        reason: error.reason,
    }
}

type Saver = fn(&Runtime, ObjectHandle) -> Option<Vec<(&'static str, Value)>>;
type Applier = Box<dyn FnOnce(&mut Runtime, ObjectHandle) -> bool>;
type Decoder = fn(&[(&str, Value)]) -> Result<Applier, SceneError>;
type Remover = fn(&mut Runtime, ObjectHandle) -> bool;

struct Entry {
    name: &'static str,
    hash: u64,
    fields: &'static [FieldSchema],
    save: Saver,
    decode: Decoder,
    remove: Remover,
}

#[derive(Default)]
pub struct SceneRegistry {
    entries: Vec<Entry>,
}

impl SceneRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<C: Component>(&mut self) -> Result<(), SceneError> {
        if self
            .entries
            .iter()
            .any(|entry| entry.name == C::SCHEMA.name)
        {
            return Err(SceneError::Duplicate(C::SCHEMA.name.to_owned()));
        }
        if weave_heart::is_reserved_component::<C>() || RESERVED_NAMES.contains(&C::SCHEMA.name) {
            return Err(SceneError::Reserved(C::SCHEMA.name.to_owned()));
        }
        self.entries.push(Entry {
            name: C::SCHEMA.name,
            hash: C::SCHEMA.hash,
            fields: C::SCHEMA.fields,
            save: |runtime, handle| {
                runtime
                    .world()
                    .with_component::<C, _>(handle, |c| c.to_values())
            },
            decode: |values| {
                let component =
                    C::from_values(values).map_err(|error: DecodeError| SceneError::Decode {
                        name: C::SCHEMA.name.to_owned(),
                        reason: format!("{error:?}"),
                    })?;
                Ok(Box::new(move |runtime: &mut Runtime, handle| {
                    runtime.insert_component(handle, component)
                }))
            },
            remove: |runtime, handle| runtime.remove_component::<C>(handle).is_some(),
        });
        Ok(())
    }

    fn find(&self, name: &str) -> Option<(usize, &Entry)> {
        self.entries
            .iter()
            .enumerate()
            .find(|(_, entry)| entry.name == name)
    }

    pub fn component_names(&self, runtime: &Runtime, object: ObjectHandle) -> Vec<&'static str> {
        self.entries
            .iter()
            .filter(|entry| (entry.save)(runtime, object).is_some())
            .map(|entry| entry.name)
            .collect()
    }

    pub fn component_values(
        &self,
        runtime: &Runtime,
        object: ObjectHandle,
        component: &str,
    ) -> Option<Vec<(&'static str, Value)>> {
        let (_, entry) = self.find(component)?;
        (entry.save)(runtime, object)
    }

    pub fn add_component(
        &self,
        runtime: &mut Runtime,
        object: ObjectHandle,
        component: &str,
        values: &[(&str, Value)],
    ) -> Result<(), SceneError> {
        let (_, entry) = self
            .find(component)
            .ok_or_else(|| SceneError::UnknownComponent {
                at: 0,
                name: component.to_owned(),
            })?;
        if (entry.save)(runtime, object).is_some() {
            return Err(SceneError::Override {
                path: component.to_owned(),
                reason: format!("the object already has a {component} component"),
            });
        }
        let applier = (entry.decode)(values)?;
        if applier(runtime, object) {
            Ok(())
        } else {
            Err(SceneError::World {
                at: 0,
                reason: "the component could not be stored".to_owned(),
            })
        }
    }

    pub fn remove_component(
        &self,
        runtime: &mut Runtime,
        object: ObjectHandle,
        component: &str,
    ) -> Result<(), SceneError> {
        let (_, entry) = self
            .find(component)
            .ok_or_else(|| SceneError::UnknownComponent {
                at: 0,
                name: component.to_owned(),
            })?;
        if (entry.remove)(runtime, object) {
            Ok(())
        } else {
            Err(SceneError::World {
                at: 0,
                reason: format!("the object has no {component} component to remove"),
            })
        }
    }

    pub fn field_names(&self, component: &str) -> Option<Vec<&'static str>> {
        self.find(component)
            .map(|(_, entry)| entry.fields.iter().map(|f| f.name).collect())
    }

    pub fn field_value(
        &self,
        runtime: &Runtime,
        object: ObjectHandle,
        component: &str,
        field: &str,
    ) -> Option<Value> {
        let (_, entry) = self.find(component)?;
        let values = (entry.save)(runtime, object)?;
        values
            .into_iter()
            .find(|(key, _)| *key == field)
            .map(|(_, value)| value)
    }

    pub fn set_field(
        &self,
        runtime: &mut Runtime,
        object: ObjectHandle,
        component: &str,
        field: &str,
        value: Value,
    ) -> Result<(), SceneError> {
        let (_, entry) = self
            .find(component)
            .ok_or_else(|| SceneError::UnknownComponent {
                at: 0,
                name: component.to_owned(),
            })?;
        if !entry.fields.iter().any(|f| f.name == field) {
            return Err(SceneError::Override {
                path: component.to_owned(),
                reason: format!("{component} has no field named {field:?}"),
            });
        }
        let mut values = (entry.save)(runtime, object).ok_or_else(|| SceneError::World {
            at: 0,
            reason: format!("the object has no {component} component"),
        })?;
        match values.iter_mut().find(|(key, _)| *key == field) {
            Some(slot) => slot.1 = value,
            None => values.push((field, value)),
        }
        let borrowed: Vec<(&str, Value)> = values.iter().map(|(k, v)| (*k, v.clone())).collect();
        let applier = (entry.decode)(&borrowed)?;
        if applier(runtime, object) {
            Ok(())
        } else {
            Err(SceneError::World {
                at: 0,
                reason: "the component could not be stored".to_owned(),
            })
        }
    }
}

#[derive(Default)]
struct StringTable {
    index: HashMap<String, u64>,
    list: Vec<String>,
}

impl StringTable {
    fn intern(&mut self, text: &str) -> u64 {
        if let Some(&index) = self.index.get(text) {
            return index;
        }
        let index = self.list.len() as u64;
        self.list.push(text.to_owned());
        self.index.insert(text.to_owned(), index);
        index
    }
}

fn write_value(w: &mut Writer, value: &Value) {
    match value {
        Value::Nothing => w.u8(0),
        Value::Bool(v) => {
            w.u8(1);
            w.u8(u8::from(*v));
        }
        Value::Int(v) => {
            w.u8(2);
            w.signed(*v);
        }
        Value::Float(v) => {
            w.u8(3);
            w.f32(*v);
        }
        Value::Double(v) => {
            w.u8(4);
            w.f64(*v);
        }
        Value::Text(v) => {
            w.u8(5);
            w.bytes(v.as_bytes());
        }
        Value::Floats(v) => {
            w.u8(6);
            w.varint(v.len() as u64);
            for &x in v {
                w.f32(x);
            }
        }
        Value::TextList(v) => {
            w.u8(7);
            w.varint(v.len() as u64);
            for item in v {
                w.bytes(item.as_bytes());
            }
        }
    }
}

const TRANSFORM_TRANSLATED: u8 = 1;
const TRANSFORM_ROTATED: u8 = 2;
const TRANSFORM_SCALED: u8 = 4;
const TRANSFORM_KNOWN: u8 = TRANSFORM_TRANSLATED | TRANSFORM_ROTATED | TRANSFORM_SCALED;
const IDENTITY_ROTATION: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const UNIT_SCALE: [f32; 3] = [1.0; 3];

fn bits_equal(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn write_transform(w: &mut Writer, transform: &Transform) {
    let mut flags = 0u8;
    if !bits_equal(&transform.translation, &[0.0; 3]) {
        flags |= TRANSFORM_TRANSLATED;
    }
    if !bits_equal(&transform.rotation, &IDENTITY_ROTATION) {
        flags |= TRANSFORM_ROTATED;
    }
    if !bits_equal(&transform.scale, &UNIT_SCALE) {
        flags |= TRANSFORM_SCALED;
    }
    w.u8(flags);
    if flags & TRANSFORM_TRANSLATED != 0 {
        for value in transform.translation {
            w.f32(value);
        }
    }
    if flags & TRANSFORM_ROTATED != 0 {
        for value in transform.rotation {
            w.f32(value);
        }
    }
    if flags & TRANSFORM_SCALED != 0 {
        for value in transform.scale {
            w.f32(value);
        }
    }
}

fn read_transform(r: &mut Reader<'_>) -> Result<Transform, CodecError> {
    let offset = r.offset();
    let flags = r.u8()?;
    if flags & !TRANSFORM_KNOWN != 0 {
        return Err(CodecError {
            offset,
            reason: format!("unknown transform flags {flags:#04x}"),
        });
    }
    let mut transform = Transform {
        translation: [0.0; 3],
        rotation: IDENTITY_ROTATION,
        scale: UNIT_SCALE,
    };
    if flags & TRANSFORM_TRANSLATED != 0 {
        for slot in &mut transform.translation {
            *slot = r.f32()?;
        }
    }
    if flags & TRANSFORM_ROTATED != 0 {
        for slot in &mut transform.rotation {
            *slot = r.f32()?;
        }
    }
    if flags & TRANSFORM_SCALED != 0 {
        for slot in &mut transform.scale {
            *slot = r.f32()?;
        }
    }
    Ok(transform)
}

fn read_text(r: &mut Reader<'_>) -> Result<String, CodecError> {
    let offset = r.offset();
    let bytes = r.bytes()?;
    String::from_utf8(bytes.to_vec()).map_err(|_| CodecError {
        offset,
        reason: "text is not valid UTF-8".to_owned(),
    })
}

fn read_value(r: &mut Reader<'_>) -> Result<Value, CodecError> {
    let offset = r.offset();
    Ok(match r.u8()? {
        0 => Value::Nothing,
        1 => match r.u8()? {
            0 => Value::Bool(false),
            1 => Value::Bool(true),
            other => {
                return Err(CodecError {
                    offset,
                    reason: format!("{other} is not a bool"),
                });
            }
        },
        2 => Value::Int(r.signed()?),
        3 => Value::Float(r.f32()?),
        4 => Value::Double(r.f64()?),
        5 => Value::Text(read_text(r)?),
        6 => {
            let count = r.count(1 << 24)?;
            let mut out = Vec::with_capacity(count.min(4096));
            for _ in 0..count {
                out.push(r.f32()?);
            }
            Value::Floats(out)
        }
        7 => {
            let count = r.count(1 << 20)?;
            let mut out = Vec::with_capacity(count.min(4096));
            for _ in 0..count {
                out.push(read_text(r)?);
            }
            Value::TextList(out)
        }
        other => {
            return Err(CodecError {
                offset,
                reason: format!("unknown value type {other}"),
            });
        }
    })
}

fn string_at(strings: &[String], index: u64, offset: usize) -> Result<String, CodecError> {
    strings.get(index as usize).cloned().ok_or(CodecError {
        offset,
        reason: format!("string {index} does not exist"),
    })
}

fn encode(
    runtime: &Runtime,
    registry: &SceneRegistry,
    roots: Vec<ObjectHandle>,
    magic: [u8; 4],
    schema_override: Option<(&str, u64)>,
) -> Result<Vec<u8>, SceneError> {
    let world = runtime.world();
    let mut strings = StringTable::default();

    let mut schemas = Writer::default();
    schemas.varint(registry.entries.len() as u64);
    for entry in &registry.entries {
        let hash = match schema_override {
            Some((name, hash)) if name == entry.name => hash,
            _ => entry.hash,
        };
        schemas.varint(strings.intern(entry.name));
        schemas.u64(hash);
        schemas.varint(entry.fields.len() as u64);
        for field in entry.fields {
            schemas.varint(strings.intern(field.name));
        }
    }

    let mut order: Vec<ObjectHandle> = Vec::new();
    let mut ordinal: HashMap<ObjectHandle, usize> = HashMap::new();
    let mut stack: Vec<ObjectHandle> = roots;
    stack.reverse();
    while let Some(handle) = stack.pop() {
        ordinal.insert(handle, order.len());
        order.push(handle);
        if let Some(children) = world.children(handle) {
            let mut kids: Vec<ObjectHandle> = children.collect();
            kids.reverse();
            stack.extend(kids);
        }
    }

    let mut objects = Writer::default();
    objects.varint(order.len() as u64);
    for &handle in &order {
        let id = world.id(handle).map_or(0, ObjectId::get);
        objects.varint(id);
        let parent = world
            .parent_of(handle)
            .and_then(|p| ordinal.get(&p).copied());
        objects.varint(parent.map_or(0, |p| p as u64 + 1));
        let name = world
            .name(handle)
            .map(|n| n.to_string())
            .unwrap_or_default();
        objects.varint(strings.intern(&name));
        write_transform(&mut objects, &world.transform(handle).unwrap_or_default());

        let mut components: Vec<(usize, Vec<(&'static str, Value)>)> = Vec::new();
        for (index, entry) in registry.entries.iter().enumerate() {
            if let Some(values) = (entry.save)(runtime, handle) {
                components.push((index, values));
            }
        }
        objects.varint(components.len() as u64);
        for (index, values) in components {
            objects.varint(index as u64);
            objects.varint(values.len() as u64);
            for (key, value) in values {
                objects.varint(strings.intern(key));
                write_value(&mut objects, &value);
            }
        }

        let provided: Vec<String> = match runtime.platform() {
            Some(platform) => world
                .with_component::<PlatformOverride, _>(handle, |o| o.scripts(platform).to_vec())
                .unwrap_or_default(),
            None => Vec::new(),
        };
        let mut scripts = Vec::new();
        for name in runtime.attachment_names(handle) {
            match name {
                Some(name) if provided.contains(&name) => {}
                Some(name) => scripts.push(name),
                None => {
                    return Err(SceneError::UnnamedScript {
                        object: world.path(handle).unwrap_or_default(),
                    });
                }
            }
        }
        objects.varint(scripts.len() as u64);
        for name in scripts {
            objects.varint(strings.intern(&name));
        }
    }

    let mut string_payload = Writer::default();
    string_payload.varint(strings.list.len() as u64);
    for text in &strings.list {
        string_payload.bytes(text.as_bytes());
    }

    Ok(assemble(
        magic,
        &schemas.buf,
        &string_payload.buf,
        &objects.buf,
    ))
}

fn chunked_len(len: usize) -> usize {
    len + 4 * len.div_ceil(CHUNK)
}

fn assemble(magic: [u8; 4], schemas: &[u8], strings: &[u8], objects: &[u8]) -> Vec<u8> {
    let index_len = 4 + 3 * (8 + 1 + 8 + 4);
    let mut offset = HEADER_LEN + index_len;
    let sections = [
        (SECTION_SCHEMAS, schemas),
        (SECTION_STRINGS, strings),
        (SECTION_OBJECTS, objects),
    ];
    let mut out = Vec::with_capacity(
        offset
            + sections
                .iter()
                .map(|(_, s)| chunked_len(s.len()))
                .sum::<usize>(),
    );
    out.extend_from_slice(&magic);
    out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    out.push(ALGORITHM_NONE);
    out.push(FLAG_CHUNK_CRC);
    out.extend_from_slice(&fnv1a(schemas).to_le_bytes());
    out.extend_from_slice(&(sections.len() as u32).to_le_bytes());
    for (id, payload) in sections {
        out.extend_from_slice(&id.to_le_bytes());
        out.push(0);
        out.extend_from_slice(&(offset as u64).to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        offset += chunked_len(payload.len());
    }
    for (_, payload) in sections {
        for chunk in payload.chunks(CHUNK) {
            out.extend_from_slice(chunk);
            out.extend_from_slice(&crc32(chunk).to_le_bytes());
        }
    }
    out
}

fn read_section(
    data: &[u8],
    offset: u64,
    length: u32,
    name: &'static str,
) -> Result<Vec<u8>, SceneError> {
    let mut pos = usize::try_from(offset).map_err(|_| SceneError::Format {
        section: name,
        offset: 0,
        reason: "the section starts beyond the file".to_owned(),
    })?;
    let mut remaining = length as usize;
    let mut out = Vec::with_capacity(remaining);
    let mut chunk_index = 0;
    while remaining > 0 {
        let take = remaining.min(CHUNK);
        let end = pos + take;
        if end + 4 > data.len() {
            return Err(SceneError::Format {
                section: name,
                offset: pos,
                reason: "the file ends inside the section".to_owned(),
            });
        }
        let payload = &data[pos..end];
        let stored = u32::from_le_bytes(data[end..end + 4].try_into().expect("four bytes"));
        if crc32(payload) != stored {
            return Err(SceneError::Checksum {
                section: name,
                chunk: chunk_index,
            });
        }
        out.extend_from_slice(payload);
        pos = end + 4;
        remaining -= take;
        chunk_index += 1;
    }
    Ok(out)
}

struct File {
    schemas: Vec<(String, u64, Vec<String>)>,
    objects: Vec<RawObject>,
}

struct RawObject {
    id: u64,
    parent: u64,
    name: String,
    transform: Transform,
    components: Vec<(usize, Vec<(String, Value)>)>,
    scripts: Vec<String>,
}

fn decode(data: &[u8], magic: [u8; 4], expected: &'static str) -> Result<File, SceneError> {
    if data.len() < HEADER_LEN {
        return Err(SceneError::Format {
            section: "header",
            offset: data.len(),
            reason: "the file is shorter than its header".to_owned(),
        });
    }
    let found: [u8; 4] = data[0..4].try_into().expect("four bytes");
    if found != magic {
        return Err(SceneError::Magic { expected, found });
    }
    let version = u16::from_le_bytes([data[4], data[5]]);
    if version != FORMAT_VERSION {
        return Err(SceneError::Version(version));
    }
    if data[6] != ALGORITHM_NONE {
        return Err(SceneError::Unsupported(format!(
            "algorithm {} (only {} is available in this build)",
            data[6], ALGORITHM_NONE
        )));
    }
    if data[7] != FLAG_CHUNK_CRC {
        return Err(SceneError::Unsupported(format!("flags {:#04x}", data[7])));
    }
    let schema_hash = u64::from_le_bytes(data[8..16].try_into().expect("eight bytes"));

    let mut index = Reader::new(&data[HEADER_LEN..]);
    let count = index.u32_checked().map_err(|e| format_error("index", e))?;
    if count as usize != SECTION_NAMES.len() {
        return Err(SceneError::Format {
            section: "index",
            offset: HEADER_LEN,
            reason: format!("expected {} sections, found {count}", SECTION_NAMES.len()),
        });
    }
    let mut records = Vec::with_capacity(SECTION_NAMES.len());
    for (expected_id, name) in SECTION_NAMES {
        let id = index.u64_checked().map_err(|e| format_error("index", e))?;
        let tier = index.u8_checked().map_err(|e| format_error("index", e))?;
        let offset = index.u64_checked().map_err(|e| format_error("index", e))?;
        let length = index.u32_checked().map_err(|e| format_error("index", e))?;
        if id != expected_id || tier != 0 {
            return Err(SceneError::Format {
                section: name,
                offset: 0,
                reason: "the index does not list the sections in order".to_owned(),
            });
        }
        records.push((name, offset, length));
    }

    let schema_payload = read_section(data, records[0].1, records[0].2, "schemas")?;
    if fnv1a(&schema_payload) != schema_hash {
        return Err(SceneError::Format {
            section: "header",
            offset: 8,
            reason: "the schema hash does not match the schema section".to_owned(),
        });
    }
    let strings_payload = read_section(data, records[1].1, records[1].2, "strings")?;
    let objects_payload = read_section(data, records[2].1, records[2].2, "objects")?;

    let mut strings_reader = Reader::new(&strings_payload);
    let string_count = strings_reader
        .count(strings_payload.len())
        .map_err(|e| format_error("strings", e))?;
    let mut strings = Vec::with_capacity(string_count);
    for _ in 0..string_count {
        strings.push(read_text(&mut strings_reader).map_err(|e| format_error("strings", e))?);
    }
    if !strings_reader.is_done() {
        return Err(SceneError::Format {
            section: "strings",
            offset: strings_reader.offset(),
            reason: "unexpected bytes after the last string".to_owned(),
        });
    }

    let mut schema_reader = Reader::new(&schema_payload);
    let schema_count = schema_reader
        .count(schema_payload.len())
        .map_err(|e| format_error("schemas", e))?;
    let mut schemas = Vec::with_capacity(schema_count);
    for _ in 0..schema_count {
        let name_index = schema_reader
            .varint()
            .map_err(|e| format_error("schemas", e))?;
        let name = string_at(&strings, name_index, schema_reader.offset())
            .map_err(|e| format_error("schemas", e))?;
        let hash = schema_reader
            .u64()
            .map_err(|e| format_error("schemas", e))?;
        let field_count = schema_reader
            .count(schema_payload.len())
            .map_err(|e| format_error("schemas", e))?;
        let mut fields = Vec::with_capacity(field_count);
        for _ in 0..field_count {
            let field_index = schema_reader
                .varint()
                .map_err(|e| format_error("schemas", e))?;
            fields.push(
                string_at(&strings, field_index, schema_reader.offset())
                    .map_err(|e| format_error("schemas", e))?,
            );
        }
        schemas.push((name, hash, fields));
    }

    let mut reader = Reader::new(&objects_payload);
    let object_count = reader
        .count(objects_payload.len())
        .map_err(|e| format_error("objects", e))?;
    let mut objects = Vec::with_capacity(object_count);
    for ordinal in 0..object_count {
        let id = reader.varint().map_err(|e| format_error("objects", e))?;
        let parent_offset = reader.offset();
        let parent = reader.varint().map_err(|e| format_error("objects", e))?;
        if parent > ordinal as u64 {
            return Err(SceneError::Format {
                section: "objects",
                offset: parent_offset,
                reason: "a parent is listed after its child".to_owned(),
            });
        }
        let name_offset = reader.offset();
        let name_index = reader.varint().map_err(|e| format_error("objects", e))?;
        let name =
            string_at(&strings, name_index, name_offset).map_err(|e| format_error("objects", e))?;
        let transform = read_transform(&mut reader).map_err(|e| format_error("objects", e))?;
        let component_count = reader
            .count(objects_payload.len())
            .map_err(|e| format_error("objects", e))?;
        let mut components = Vec::with_capacity(component_count);
        for _ in 0..component_count {
            let schema = reader
                .count(schemas.len())
                .map_err(|e| format_error("objects", e))?;
            let field_count = reader
                .count(objects_payload.len())
                .map_err(|e| format_error("objects", e))?;
            let mut values = Vec::with_capacity(field_count);
            for _ in 0..field_count {
                let key_offset = reader.offset();
                let key_index = reader.varint().map_err(|e| format_error("objects", e))?;
                let key = string_at(&strings, key_index, key_offset)
                    .map_err(|e| format_error("objects", e))?;
                let value = read_value(&mut reader).map_err(|e| format_error("objects", e))?;
                values.push((key, value));
            }
            components.push((schema, values));
        }
        let script_count = reader
            .count(objects_payload.len())
            .map_err(|e| format_error("objects", e))?;
        let mut scripts = Vec::with_capacity(script_count);
        for _ in 0..script_count {
            let script_offset = reader.offset();
            let script_index = reader.varint().map_err(|e| format_error("objects", e))?;
            scripts.push(
                string_at(&strings, script_index, script_offset)
                    .map_err(|e| format_error("objects", e))?,
            );
        }
        objects.push(RawObject {
            id,
            parent,
            name,
            transform,
            components,
            scripts,
        });
    }
    if !reader.is_done() {
        return Err(SceneError::Format {
            section: "objects",
            offset: reader.offset(),
            reason: "unexpected bytes after the last object".to_owned(),
        });
    }
    Ok(File { schemas, objects })
}

struct ComponentData {
    at: usize,
    entry: usize,
    values: Vec<(String, Value)>,
}

struct Node {
    at: usize,
    id: u64,
    name: String,
    parent: Option<u64>,
    transform: Option<Transform>,
    components: Vec<ComponentData>,
    scripts: Vec<(usize, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Override {
    pub path: String,
    pub component: String,
    pub fields: Vec<(String, Value)>,
}

fn to_nodes(file: File, registry: &SceneRegistry) -> Result<Vec<Node>, SceneError> {
    let mut schema_map: Vec<Option<usize>> = Vec::with_capacity(file.schemas.len());
    for (name, hash, _) in &file.schemas {
        schema_map.push(match registry.find(name) {
            Some((index, entry)) if entry.hash == *hash => Some(index),
            Some((_, entry)) => {
                return Err(SceneError::SchemaChanged {
                    name: name.clone(),
                    expected: entry.hash,
                    found: *hash,
                });
            }
            None => None,
        });
    }
    let mut nodes = Vec::with_capacity(file.objects.len());
    let mut ids_by_ordinal = Vec::with_capacity(file.objects.len());
    for (ordinal, object) in file.objects.into_iter().enumerate() {
        let at = ordinal + 1;
        ids_by_ordinal.push(object.id);
        let parent = if object.parent == 0 {
            None
        } else {
            Some(ids_by_ordinal[object.parent as usize - 1])
        };
        let mut components = Vec::with_capacity(object.components.len());
        for (schema, values) in object.components {
            let name = file
                .schemas
                .get(schema)
                .map_or_else(String::new, |s| s.0.clone());
            let entry = schema_map
                .get(schema)
                .copied()
                .flatten()
                .ok_or(SceneError::UnknownComponent { at, name })?;
            components.push(ComponentData { at, entry, values });
        }
        let scripts = object.scripts.into_iter().map(|name| (at, name)).collect();
        nodes.push(Node {
            at,
            id: object.id,
            name: object.name,
            parent,
            transform: Some(object.transform),
            components,
            scripts,
        });
    }
    Ok(nodes)
}

fn apply_overrides(
    nodes: &mut [Node],
    registry: &SceneRegistry,
    overrides: &[Override],
) -> Result<(), SceneError> {
    if overrides.is_empty() {
        return Ok(());
    }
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
    for ov in overrides {
        let mut target = *root;
        for segment in ov.path.split('/').filter(|s| !s.is_empty()) {
            let parent_id = nodes[target].id;
            target = nodes
                .iter()
                .position(|n| n.parent == Some(parent_id) && n.name == segment)
                .ok_or_else(|| SceneError::Override {
                    path: ov.path.clone(),
                    reason: format!("there is no object named {segment:?} here"),
                })?;
        }
        let (entry_index, entry) =
            registry
                .find(&ov.component)
                .ok_or_else(|| SceneError::UnknownComponent {
                    at: 0,
                    name: ov.component.clone(),
                })?;
        let node = &mut nodes[target];
        let component = node
            .components
            .iter_mut()
            .find(|c| c.entry == entry_index)
            .ok_or_else(|| SceneError::Override {
                path: ov.path.clone(),
                reason: format!("the object has no {} component", ov.component),
            })?;
        for (key, value) in &ov.fields {
            if !entry.fields.iter().any(|f| f.name == key) {
                return Err(SceneError::Override {
                    path: ov.path.clone(),
                    reason: format!("{} has no field named {key:?}", ov.component),
                });
            }
            match component.values.iter_mut().find(|(k, _)| k == key) {
                Some(slot) => slot.1 = value.clone(),
                None => component.values.push((key.clone(), value.clone())),
            }
        }
    }
    Ok(())
}

struct Prepared {
    at: usize,
    id: u64,
    name: String,
    parent: Option<u64>,
    transform: Option<Transform>,
    appliers: Vec<(usize, Applier)>,
    scripts: Vec<(usize, String)>,
}

fn validate_and_decode(
    nodes: Vec<Node>,
    registry: &SceneRegistry,
    runtime: &Runtime,
    keep_ids: bool,
    root_parent: Option<ObjectHandle>,
) -> Result<Vec<Prepared>, SceneError> {
    let world = runtime.world();
    let mut seen_ids: HashSet<u64> = HashSet::new();
    let mut names: HashSet<(Option<u64>, String)> = HashSet::new();
    match root_parent {
        Some(parent) => {
            for child in world.children(parent).into_iter().flatten() {
                if let Some(name) = world.name(child) {
                    names.insert((None, name.to_string()));
                }
            }
        }
        None => {
            for root in world.roots() {
                if let Some(name) = world.name(root) {
                    names.insert((None, name.to_string()));
                }
            }
        }
    }
    let mut prepared = Vec::with_capacity(nodes.len());
    for node in nodes {
        if node
            .parent
            .is_some_and(|parent| !seen_ids.contains(&parent))
        {
            return Err(SceneError::World {
                at: node.at,
                reason: format!("the parent of object {} is not defined above it", node.id),
            });
        }
        if !seen_ids.insert(node.id) || (keep_ids && world.by_id(ObjectId::new(node.id)).is_some())
        {
            return Err(SceneError::World {
                at: node.at,
                reason: format!("object id {} is already in use", node.id),
            });
        }
        if node.name.is_empty() || node.name.contains('/') {
            return Err(SceneError::World {
                at: node.at,
                reason: format!("{:?} is not a valid object name", node.name),
            });
        }
        if !names.insert((node.parent, node.name.clone())) {
            return Err(SceneError::World {
                at: node.at,
                reason: format!("two siblings are named {:?}", node.name),
            });
        }
        let mut appliers = Vec::with_capacity(node.components.len());
        for component in &node.components {
            let entry = &registry.entries[component.entry];
            let borrowed: Vec<(&str, Value)> = component
                .values
                .iter()
                .map(|(k, v)| (k.as_str(), v.clone()))
                .collect();
            let applier = (entry.decode)(&borrowed).map_err(|error| match error {
                SceneError::Decode { name, reason } => SceneError::Decode {
                    name,
                    reason: format!("object #{}: {reason}", component.at),
                },
                other => other,
            })?;
            appliers.push((component.at, applier));
        }
        for (at, name) in &node.scripts {
            if !runtime.has_script(name) {
                return Err(SceneError::UnknownScript {
                    at: *at,
                    name: name.clone(),
                });
            }
        }
        prepared.push(Prepared {
            at: node.at,
            id: node.id,
            name: node.name,
            parent: node.parent,
            transform: node.transform,
            appliers,
            scripts: node.scripts,
        });
    }
    Ok(prepared)
}

fn apply(
    prepared: Vec<Prepared>,
    runtime: &mut Runtime,
    keep_ids: bool,
    root_parent: Option<ObjectHandle>,
) -> Result<Vec<ObjectHandle>, SceneError> {
    let mut by_file_id: HashMap<u64, ObjectHandle> = HashMap::new();
    let mut roots = Vec::new();
    for item in prepared {
        let parent = match item.parent {
            None => root_parent,
            Some(pid) => by_file_id.get(&pid).copied(),
        };
        let spawned = if keep_ids {
            runtime.spawn_with_id(ObjectId::new(item.id), parent, &item.name)
        } else {
            runtime.spawn(parent, &item.name)
        };
        let handle = spawned.map_err(|error: SpawnError| SceneError::World {
            at: item.at,
            reason: format!("{error:?}"),
        })?;
        by_file_id.insert(item.id, handle);
        if item.parent.is_none() {
            roots.push(handle);
        }
        if let Some(transform) = item.transform {
            runtime.set_transform(handle, transform);
        }
        for (at, applier) in item.appliers {
            if !applier(runtime, handle) {
                return Err(SceneError::World {
                    at,
                    reason: "the component could not be stored on the object".to_owned(),
                });
            }
        }
        for (at, name) in item.scripts {
            runtime
                .attach_modular(handle, &name)
                .map_err(|error| SceneError::World {
                    at,
                    reason: format!("{error:?}"),
                })?;
        }
    }
    Ok(roots)
}

fn load_nodes(
    bytes: &[u8],
    magic: [u8; 4],
    expected: &'static str,
    registry: &SceneRegistry,
) -> Result<Vec<Node>, SceneError> {
    to_nodes(decode(bytes, magic, expected)?, registry)
}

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
    let nodes = load_nodes(bytes, SCENE_MAGIC, "scene", registry)?;
    let prepared = validate_and_decode(nodes, registry, runtime, true, None)?;
    apply(prepared, runtime, true, None)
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
    let mut nodes = load_nodes(bytes, OBJECT_MAGIC, "object", registry)?;
    if nodes.iter().filter(|n| n.parent.is_none()).count() != 1 {
        return Err(SceneError::Unsupported(
            "an object file holds exactly one root object".to_owned(),
        ));
    }
    apply_overrides(&mut nodes, registry, overrides)?;
    let prepared = validate_and_decode(nodes, registry, runtime, false, parent)?;
    let roots = apply(prepared, runtime, false, parent)?;
    Ok(roots[0])
}

pub fn instantiate_object_named(
    bytes: &[u8],
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
    name: &str,
) -> Result<ObjectHandle, SceneError> {
    let mut nodes = load_nodes(bytes, OBJECT_MAGIC, "object", registry)?;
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
    let prepared = validate_and_decode(nodes, registry, runtime, false, parent)?;
    let roots = apply(prepared, runtime, false, parent)?;
    Ok(roots[0])
}

pub fn instantiate_object_unique(
    bytes: &[u8],
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
) -> Result<ObjectHandle, SceneError> {
    let nodes = load_nodes(bytes, OBJECT_MAGIC, "object", registry)?;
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
        (2..)
            .map(|n| format!("{wanted} {n}"))
            .find(|candidate| !taken(candidate))
            .expect("some number is free")
    };
    instantiate_object_named(bytes, registry, runtime, parent, &name)
}

pub fn restore_object(
    bytes: &[u8],
    registry: &SceneRegistry,
    runtime: &mut Runtime,
    parent: Option<ObjectHandle>,
) -> Result<ObjectHandle, SceneError> {
    let nodes = load_nodes(bytes, OBJECT_MAGIC, "object", registry)?;
    let prepared = validate_and_decode(nodes, registry, runtime, true, parent)?;
    let roots = apply(prepared, runtime, true, parent)?;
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
