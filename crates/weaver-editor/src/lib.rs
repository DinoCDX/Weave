use std::fmt;
use std::path::Path;

pub mod code;
pub mod fuzzy;

use weave_heart::{ObjectHandle, ObjectId, Runtime, SpawnError, Transform, Value};
use weave_loom::{SceneError, SceneRegistry};

#[derive(Debug)]
pub enum EditorError {
    Scene(SceneError),
    Spawn(SpawnError),
    Reparent(String),
    MissingObject(ObjectId),
    Refused(String),
}

impl fmt::Display for EditorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scene(error) => write!(f, "{error}"),
            Self::Spawn(error) => write!(f, "{error:?}"),
            Self::Reparent(reason) => write!(f, "{reason}"),
            Self::MissingObject(id) => write!(f, "object {} does not exist", id.get()),
            Self::Refused(reason) => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for EditorError {}

impl From<SceneError> for EditorError {
    fn from(error: SceneError) -> Self {
        Self::Scene(error)
    }
}

#[derive(Debug, Clone)]
pub enum Edit {
    Spawn {
        id: ObjectId,
        parent: Option<ObjectId>,
        name: String,
    },
    Delete {
        id: ObjectId,
        snapshot: Vec<u8>,
        parent: Option<ObjectId>,
    },
    Duplicate {
        root: ObjectId,
        snapshot: Vec<u8>,
        parent: Option<ObjectId>,
    },
    Rename {
        id: ObjectId,
        before: String,
        after: String,
    },
    Reparent {
        id: ObjectId,
        before: Option<ObjectId>,
        after: Option<ObjectId>,
    },
    SetTransform {
        id: ObjectId,
        before: Transform,
        after: Transform,
    },
    SetField {
        id: ObjectId,
        component: String,
        field: String,
        before: Value,
        after: Value,
    },
    AttachScript {
        id: ObjectId,
        name: String,
    },
    DetachScript {
        id: ObjectId,
        name: String,
    },
    AddComponent {
        id: ObjectId,
        component: String,
        values: Vec<(String, Value)>,
    },
    RemoveComponent {
        id: ObjectId,
        component: String,
        values: Vec<(String, Value)>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct HierarchyRow {
    pub id: ObjectId,
    pub name: String,
    pub depth: usize,
    pub path: String,
}

pub struct Document {
    runtime: Runtime,
    registry: SceneRegistry,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    selection: Vec<ObjectId>,
}

impl Document {
    pub fn new(runtime: Runtime, registry: SceneRegistry) -> Self {
        Self {
            runtime,
            registry,
            undo: Vec::new(),
            redo: Vec::new(),
            selection: Vec::new(),
        }
    }

    pub fn runtime(&self) -> &Runtime {
        &self.runtime
    }

    pub fn registry(&self) -> &SceneRegistry {
        &self.registry
    }

    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn select(&mut self, ids: &[ObjectId]) {
        self.selection = ids.to_vec();
    }

    pub fn selected(&self) -> &[ObjectId] {
        &self.selection
    }

    pub fn handle(&self, id: ObjectId) -> Result<ObjectHandle, EditorError> {
        self.runtime
            .world()
            .by_id(id)
            .ok_or(EditorError::MissingObject(id))
    }

    pub fn id_of(&self, handle: ObjectHandle) -> Option<ObjectId> {
        self.runtime.world().id(handle)
    }

    pub fn path_of(&self, id: ObjectId) -> Result<String, EditorError> {
        let handle = self.handle(id)?;
        Ok(self.runtime.world().path(handle).unwrap_or_default())
    }

    pub fn hierarchy(&self) -> Vec<HierarchyRow> {
        let world = self.runtime.world();
        let mut rows = Vec::new();
        let mut stack: Vec<(ObjectHandle, usize)> = world.roots().map(|r| (r, 0)).collect();
        stack.reverse();
        while let Some((handle, depth)) = stack.pop() {
            if let Some(id) = world.id(handle) {
                rows.push(HierarchyRow {
                    id,
                    name: world
                        .name(handle)
                        .map(|n| n.to_string())
                        .unwrap_or_default(),
                    depth,
                    path: world.path(handle).unwrap_or_default(),
                });
            }
            if let Some(children) = world.children(handle) {
                let mut kids: Vec<(ObjectHandle, usize)> =
                    children.map(|c| (c, depth + 1)).collect();
                kids.reverse();
                stack.extend(kids);
            }
        }
        rows
    }

    pub fn spawn_object(
        &mut self,
        parent: Option<ObjectId>,
        name: &str,
    ) -> Result<ObjectId, EditorError> {
        let parent_handle = match parent {
            Some(id) => Some(self.handle(id)?),
            None => None,
        };
        let handle = self
            .runtime
            .spawn(parent_handle, name)
            .map_err(EditorError::Spawn)?;
        let id = self
            .id_of(handle)
            .ok_or_else(|| EditorError::Refused("the new object has no id".to_owned()))?;
        self.record(Edit::Spawn {
            id,
            parent,
            name: name.to_owned(),
        });
        Ok(id)
    }

    pub fn delete_object(&mut self, id: ObjectId) -> Result<(), EditorError> {
        let handle = self.handle(id)?;
        let parent = self.parent_id(handle);
        let snapshot = weave_loom::save_object(&self.runtime, &self.registry, handle)?;
        if !self.runtime.despawn(handle) {
            return Err(EditorError::Refused(
                "the object or one of its children is loaded; unload it before deleting".to_owned(),
            ));
        }
        self.selection.retain(|s| *s != id);
        self.record(Edit::Delete {
            id,
            snapshot,
            parent,
        });
        Ok(())
    }

    pub fn add_component(
        &mut self,
        id: ObjectId,
        component: &str,
        values: &[(&str, Value)],
    ) -> Result<(), EditorError> {
        let handle = self.handle(id)?;
        self.registry
            .add_component(&mut self.runtime, handle, component, values)?;
        self.record(Edit::AddComponent {
            id,
            component: component.to_owned(),
            values: values
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.clone()))
                .collect(),
        });
        Ok(())
    }

    pub fn remove_component(&mut self, id: ObjectId, component: &str) -> Result<(), EditorError> {
        let handle = self.handle(id)?;
        let values = self
            .registry
            .component_values(&self.runtime, handle, component)
            .ok_or_else(|| {
                EditorError::Refused(format!("the object has no {component} component"))
            })?;
        self.registry
            .remove_component(&mut self.runtime, handle, component)?;
        self.record(Edit::RemoveComponent {
            id,
            component: component.to_owned(),
            values: values.into_iter().map(|(k, v)| (k.to_owned(), v)).collect(),
        });
        Ok(())
    }

    pub fn duplicate_object(&mut self, id: ObjectId) -> Result<ObjectId, EditorError> {
        let handle = self.handle(id)?;
        let parent = self.parent_id(handle);
        let parent_handle = match parent {
            Some(p) => Some(self.handle(p)?),
            None => None,
        };
        let snapshot = weave_loom::save_object(&self.runtime, &self.registry, handle)?;
        let base = self
            .runtime
            .world()
            .name(handle)
            .map(|n| n.to_string())
            .unwrap_or_default();
        let unique = self.free_name(parent_handle, &format!("{base} copy"));
        let copy = weave_loom::instantiate_object_named(
            &snapshot,
            &self.registry,
            &mut self.runtime,
            parent_handle,
            &unique,
        )?;
        let root = self
            .id_of(copy)
            .ok_or_else(|| EditorError::Refused("the copy has no id".to_owned()))?;
        let copied = weave_loom::save_object(&self.runtime, &self.registry, copy)?;
        self.record(Edit::Duplicate {
            root,
            snapshot: copied,
            parent,
        });
        Ok(root)
    }

    pub fn rename_object(&mut self, id: ObjectId, name: &str) -> Result<(), EditorError> {
        let handle = self.handle(id)?;
        let before = self
            .runtime
            .world()
            .name(handle)
            .map(|n| n.to_string())
            .unwrap_or_default();
        if before == name {
            return Ok(());
        }
        self.runtime
            .rename(handle, name)
            .map_err(EditorError::Spawn)?;
        self.record(Edit::Rename {
            id,
            before,
            after: name.to_owned(),
        });
        Ok(())
    }

    pub fn reparent_object(
        &mut self,
        id: ObjectId,
        parent: Option<ObjectId>,
    ) -> Result<(), EditorError> {
        let handle = self.handle(id)?;
        let before = self.parent_id(handle);
        let parent_handle = match parent {
            Some(p) => Some(self.handle(p)?),
            None => None,
        };
        self.runtime
            .reparent(handle, parent_handle)
            .map_err(|error| EditorError::Reparent(format!("{error:?}")))?;
        self.record(Edit::Reparent {
            id,
            before,
            after: parent,
        });
        Ok(())
    }

    pub fn set_transform(&mut self, id: ObjectId, transform: Transform) -> Result<(), EditorError> {
        let handle = self.handle(id)?;
        let before = self.runtime.world().transform(handle).unwrap_or_default();
        self.runtime.set_transform(handle, transform);
        self.record(Edit::SetTransform {
            id,
            before,
            after: transform,
        });
        Ok(())
    }

    pub fn set_field(
        &mut self,
        id: ObjectId,
        component: &str,
        field: &str,
        value: Value,
    ) -> Result<(), EditorError> {
        let handle = self.handle(id)?;
        let before = self
            .registry
            .field_value(&self.runtime, handle, component, field)
            .ok_or_else(|| {
                EditorError::Refused(format!("the object has no {component}.{field}"))
            })?;
        self.registry
            .set_field(&mut self.runtime, handle, component, field, value.clone())?;
        self.record(Edit::SetField {
            id,
            component: component.to_owned(),
            field: field.to_owned(),
            before,
            after: value,
        });
        Ok(())
    }

    pub fn attach_script(&mut self, id: ObjectId, name: &str) -> Result<(), EditorError> {
        let handle = self.handle(id)?;
        self.runtime
            .attach_modular(handle, name)
            .map_err(|error| EditorError::Refused(format!("{error:?}")))?;
        self.record(Edit::AttachScript {
            id,
            name: name.to_owned(),
        });
        Ok(())
    }

    pub fn undo(&mut self) -> Result<bool, EditorError> {
        let Some(edit) = self.undo.pop() else {
            return Ok(false);
        };
        self.apply(&edit, false)?;
        self.redo.push(edit);
        Ok(true)
    }

    pub fn redo(&mut self) -> Result<bool, EditorError> {
        let Some(edit) = self.redo.pop() else {
            return Ok(false);
        };
        self.apply(&edit, true)?;
        self.undo.push(edit);
        Ok(true)
    }

    pub fn add_object_file(
        &mut self,
        path: &Path,
        parent: Option<ObjectId>,
    ) -> Result<ObjectId, EditorError> {
        let parent_handle = match parent {
            Some(p) => Some(self.handle(p)?),
            None => None,
        };
        let copy = weave_loom::read_object_file_unique(
            path,
            &self.registry,
            &mut self.runtime,
            parent_handle,
        )?;
        let root = self
            .id_of(copy)
            .ok_or_else(|| EditorError::Refused("the new object has no id".to_owned()))?;
        let snapshot = weave_loom::save_object(&self.runtime, &self.registry, copy)?;
        self.record(Edit::Duplicate {
            root,
            snapshot,
            parent,
        });
        Ok(root)
    }

    pub fn save_object_to(&self, path: &Path, id: ObjectId) -> Result<(), EditorError> {
        let handle = self.handle(id)?;
        Ok(weave_loom::write_object_file(
            path,
            &self.runtime,
            &self.registry,
            handle,
        )?)
    }

    pub fn detach_script(&mut self, id: ObjectId, name: &str) -> Result<(), EditorError> {
        let handle = self.handle(id)?;
        if !self.runtime.detach_last_named(handle, name) {
            return Err(EditorError::Refused(format!(
                "{name} is not attached, or the object is loaded"
            )));
        }
        self.record(Edit::DetachScript {
            id,
            name: name.to_owned(),
        });
        Ok(())
    }

    pub fn save(&self, path: &Path) -> Result<(), EditorError> {
        Ok(weave_loom::write_scene_file(
            path,
            &self.runtime,
            &self.registry,
        )?)
    }

    pub fn save_bytes(&self) -> Result<Vec<u8>, EditorError> {
        Ok(weave_loom::save_scene(&self.runtime, &self.registry)?)
    }

    pub fn open(&mut self, path: &Path) -> Result<Vec<ObjectId>, EditorError> {
        let roots = weave_loom::read_scene_file(path, &self.registry, &mut self.runtime)?;
        Ok(roots.into_iter().filter_map(|r| self.id_of(r)).collect())
    }

    fn free_name(&self, parent: Option<ObjectHandle>, wanted: &str) -> String {
        let world = self.runtime.world();
        let taken = |name: &str| match parent {
            Some(p) => world
                .children(p)
                .into_iter()
                .flatten()
                .any(|c| world.name(c).is_some_and(|n| n.as_ref() == name)),
            None => world
                .roots()
                .any(|c| world.name(c).is_some_and(|n| n.as_ref() == name)),
        };
        if !taken(wanted) {
            return wanted.to_owned();
        }
        let mut n = 2u32;
        loop {
            let candidate = format!("{wanted} {n}");
            if !taken(&candidate) {
                break candidate;
            }
            n += 1;
        }
    }

    fn parent_id(&self, handle: ObjectHandle) -> Option<ObjectId> {
        self.runtime
            .world()
            .parent_of(handle)
            .and_then(|p| self.id_of(p))
    }

    fn record(&mut self, edit: Edit) {
        self.undo.push(edit);
        self.redo.clear();
    }

    fn apply(&mut self, edit: &Edit, forward: bool) -> Result<(), EditorError> {
        match edit {
            Edit::Spawn { id, parent, name } => {
                if forward {
                    let parent_handle = match parent {
                        Some(p) => Some(self.handle(*p)?),
                        None => None,
                    };
                    self.runtime
                        .spawn_with_id(*id, parent_handle, name)
                        .map_err(EditorError::Spawn)?;
                } else {
                    let handle = self.handle(*id)?;
                    self.runtime.despawn(handle);
                }
            }
            Edit::Delete {
                id,
                snapshot,
                parent,
            } => {
                if forward {
                    let handle = self.handle(*id)?;
                    self.runtime.despawn(handle);
                } else {
                    let parent_handle = match parent {
                        Some(p) => Some(self.handle(*p)?),
                        None => None,
                    };
                    weave_loom::restore_object(
                        snapshot,
                        &self.registry,
                        &mut self.runtime,
                        parent_handle,
                    )?;
                }
            }
            Edit::Duplicate {
                root,
                snapshot,
                parent,
            } => {
                if forward {
                    let parent_handle = match parent {
                        Some(p) => Some(self.handle(*p)?),
                        None => None,
                    };
                    weave_loom::restore_object(
                        snapshot,
                        &self.registry,
                        &mut self.runtime,
                        parent_handle,
                    )?;
                } else {
                    let handle = self.handle(*root)?;
                    self.runtime.despawn(handle);
                }
            }
            Edit::Rename { id, before, after } => {
                let handle = self.handle(*id)?;
                let name = if forward { after } else { before };
                self.runtime
                    .rename(handle, name)
                    .map_err(EditorError::Spawn)?;
            }
            Edit::Reparent { id, before, after } => {
                let handle = self.handle(*id)?;
                let target = if forward { after } else { before };
                let parent_handle = match target {
                    Some(p) => Some(self.handle(*p)?),
                    None => None,
                };
                self.runtime
                    .reparent(handle, parent_handle)
                    .map_err(|error| EditorError::Reparent(format!("{error:?}")))?;
            }
            Edit::SetTransform { id, before, after } => {
                let handle = self.handle(*id)?;
                self.runtime
                    .set_transform(handle, if forward { *after } else { *before });
            }
            Edit::SetField {
                id,
                component,
                field,
                before,
                after,
            } => {
                let handle = self.handle(*id)?;
                let value = if forward { after } else { before };
                self.registry.set_field(
                    &mut self.runtime,
                    handle,
                    component,
                    field,
                    value.clone(),
                )?;
            }
            Edit::DetachScript { id, name } => {
                let handle = self.handle(*id)?;
                if forward {
                    if !self.runtime.detach_last_named(handle, name) {
                        return Err(EditorError::Refused(format!("{name} is not attached")));
                    }
                } else {
                    self.runtime
                        .attach_modular(handle, name)
                        .map_err(|error| EditorError::Refused(format!("{error:?}")))?;
                }
            }
            Edit::AddComponent {
                id,
                component,
                values,
            } => {
                let handle = self.handle(*id)?;
                let borrowed: Vec<(&str, Value)> = values
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.clone()))
                    .collect();
                if forward {
                    self.registry
                        .add_component(&mut self.runtime, handle, component, &borrowed)?;
                } else {
                    self.registry
                        .remove_component(&mut self.runtime, handle, component)?;
                }
            }
            Edit::RemoveComponent {
                id,
                component,
                values,
            } => {
                let handle = self.handle(*id)?;
                let borrowed: Vec<(&str, Value)> = values
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.clone()))
                    .collect();
                if forward {
                    self.registry
                        .remove_component(&mut self.runtime, handle, component)?;
                } else {
                    self.registry
                        .add_component(&mut self.runtime, handle, component, &borrowed)?;
                }
            }
            Edit::AttachScript { id, name } => {
                let handle = self.handle(*id)?;
                if forward {
                    self.runtime
                        .attach_modular(handle, name)
                        .map_err(|error| EditorError::Refused(format!("{error:?}")))?;
                } else if !self.runtime.detach_last_named(handle, name) {
                    return Err(EditorError::Refused(format!(
                        "{name} is loaded and cannot be detached"
                    )));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
