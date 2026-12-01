use std::any::TypeId;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::component::Component;
use crate::error::{ReparentError, SpawnError};
use crate::object::{HandleBuild, Name, ObjectHandle, ObjectId, Transform};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IdTag(ObjectId);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ParentLink(Option<ObjectHandle>);

#[derive(Default)]
struct Children {
    by_id: BTreeMap<ObjectId, ObjectHandle>,
    by_name: HashMap<Arc<str>, ObjectHandle>,
}

impl Children {
    fn insert(&mut self, id: ObjectId, name: Arc<str>, handle: ObjectHandle) {
        self.by_id.insert(id, handle);
        self.by_name.insert(name, handle);
    }

    fn remove(&mut self, id: ObjectId, name: &str) {
        self.by_id.remove(&id);
        self.by_name.remove(name);
    }

    fn contains_name(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }
}

pub struct ObjectWorld {
    groups: crate::groups::Groups,
    store: hecs::World,
    by_id: BTreeMap<ObjectId, ObjectHandle>,
    children: HashMap<ObjectHandle, Children, HandleBuild>,
    roots: Children,
    next_id: u64,
    revision: u64,
}

impl Default for ObjectWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl ObjectWorld {
    pub fn new() -> Self {
        Self {
            store: hecs::World::new(),
            by_id: BTreeMap::new(),
            children: HashMap::default(),
            roots: Children::default(),
            next_id: 1,
            revision: 0,
            groups: crate::groups::Groups::default(),
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn subtree(&self, handle: ObjectHandle) -> Vec<ObjectHandle> {
        let mut out = Vec::new();
        if !self.contains(handle) {
            return out;
        }
        let mut stack = vec![handle];
        while let Some(current) = stack.pop() {
            out.push(current);
            if let Some(children) = self.children.get(&current) {
                let mut kids: Vec<ObjectHandle> = children.by_id.values().copied().collect();
                kids.reverse();
                stack.extend(kids);
            }
        }
        out
    }

    pub fn depth(&self, handle: ObjectHandle) -> Option<usize> {
        if !self.contains(handle) {
            return None;
        }
        let mut depth = 0;
        let mut current = self.parent_link(handle)?;
        while let Some(parent) = current {
            depth += 1;
            current = self.parent_link(parent)?;
        }
        Some(depth)
    }

    pub fn join_group(
        &mut self,
        handle: ObjectHandle,
        group: &str,
    ) -> Result<bool, crate::groups::GroupError> {
        let id = self
            .id(handle)
            .ok_or(crate::groups::GroupError::StaleObject)?;
        let changed = self.groups.join(id, group)?;
        if changed {
            self.revision += 1;
        }
        Ok(changed)
    }

    pub fn create_group(&mut self, group: &str) -> Result<bool, crate::groups::GroupError> {
        let changed = self.groups.ensure(group)?;
        if changed {
            self.revision += 1;
        }
        Ok(changed)
    }

    pub fn leave_group(&mut self, handle: ObjectHandle, group: &str) -> bool {
        let Some(id) = self.id(handle) else {
            return false;
        };
        let changed = self.groups.leave(id, group);
        if changed {
            self.revision += 1;
        }
        changed
    }

    pub fn is_in_group(&self, handle: ObjectHandle, group: &str) -> bool {
        self.id(handle)
            .is_some_and(|id| self.groups.is_member(id, group))
    }

    pub fn groups_of(&self, handle: ObjectHandle) -> Vec<std::sync::Arc<str>> {
        self.id(handle)
            .map(|id| self.groups.groups_of(id))
            .unwrap_or_default()
    }

    pub fn group_members(&self, group: &str) -> Vec<ObjectHandle> {
        self.groups
            .members(group)
            .into_iter()
            .filter_map(|id| self.by_id.get(&id).copied())
            .collect()
    }

    pub fn group_names(&self) -> Vec<std::sync::Arc<str>> {
        self.groups.names()
    }

    pub fn set_group_persistent(
        &mut self,
        group: &str,
        persistent: bool,
    ) -> Result<bool, crate::groups::GroupError> {
        let changed = self.groups.set_persistent(group, persistent)?;
        if changed {
            self.revision += 1;
        }
        Ok(changed)
    }

    pub fn group_is_persistent(&self, group: &str) -> bool {
        self.groups.is_persistent(group)
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    pub fn spawn(
        &mut self,
        parent: Option<ObjectHandle>,
        name: &str,
    ) -> Result<ObjectHandle, SpawnError> {
        let id = ObjectId::new(self.next_id);
        let handle = self.insert(id, parent, name)?;
        self.next_id = self.next_id.saturating_add(1);
        Ok(handle)
    }

    pub fn spawn_with_id(
        &mut self,
        id: ObjectId,
        parent: Option<ObjectHandle>,
        name: &str,
    ) -> Result<ObjectHandle, SpawnError> {
        let handle = self.insert(id, parent, name)?;
        self.next_id = self.next_id.max(id.get().saturating_add(1));
        Ok(handle)
    }

    pub fn rename(&mut self, handle: ObjectHandle, name: &str) -> Result<(), SpawnError> {
        validate_name(name)?;
        let id = self
            .id_of(handle)
            .ok_or_else(|| SpawnError::InvalidName(name.to_owned()))?;
        let old = self
            .name_of(handle)
            .ok_or_else(|| SpawnError::InvalidName(name.to_owned()))?;
        if old.as_ref() == name {
            return Ok(());
        }
        let parent = self.parent_link(handle).unwrap_or(None);
        if self.siblings_checked_result(parent)?.contains_name(name) {
            return Err(SpawnError::DuplicateName {
                parent,
                name: name.to_owned(),
            });
        }
        let shared: Arc<str> = Arc::from(name);
        self.siblings_mut(parent).remove(id, &old);
        if let Ok(mut stored) = self.store.get::<&mut Name>(handle.0) {
            stored.value = Arc::clone(&shared);
        }
        self.siblings_mut(parent).insert(id, shared, handle);
        self.revision += 1;
        Ok(())
    }

    pub fn despawn(&mut self, handle: ObjectHandle) -> bool {
        if !self.contains(handle) {
            return false;
        }
        let parent = self.parent_link(handle).unwrap_or(None);
        let (Some(id), Some(name)) = (self.id_of(handle), self.name_of(handle)) else {
            return false;
        };
        self.siblings_mut(parent).remove(id, &name);

        let mut stack = vec![handle];
        while let Some(current) = stack.pop() {
            if let Some(children) = self.children.remove(&current) {
                stack.extend(children.by_id.values().copied());
            }
            if let Some(id) = self.id_of(current) {
                self.by_id.remove(&id);
                self.groups.forget(id);
            }
            let _ = self.store.despawn(current.0);
        }
        self.revision += 1;
        true
    }

    pub fn reparent(
        &mut self,
        object: ObjectHandle,
        parent: Option<ObjectHandle>,
    ) -> Result<(), ReparentError> {
        let Some(old_parent) = self.parent_link(object) else {
            return Err(ReparentError::StaleObject(object));
        };
        if let Some(target) = parent {
            if !self.contains(target) {
                return Err(ReparentError::StaleParent(target));
            }
            if self.is_at_or_below(target, object) {
                return Err(ReparentError::Cycle);
            }
        }
        if old_parent == parent {
            return Ok(());
        }

        let (Some(id), Some(name)) = (self.id_of(object), self.name_of(object)) else {
            return Err(ReparentError::StaleObject(object));
        };
        if self
            .siblings_checked(parent)
            .is_some_and(|siblings| siblings.contains_name(&name))
        {
            return Err(ReparentError::DuplicateName {
                parent,
                name: name.to_string(),
            });
        }

        self.siblings_mut(old_parent).remove(id, &name);
        self.siblings_mut(parent).insert(id, name, object);
        if let Ok(mut link) = self.store.get::<&mut ParentLink>(object.0) {
            link.0 = parent;
        }
        self.revision += 1;
        Ok(())
    }

    pub fn contains(&self, handle: ObjectHandle) -> bool {
        self.store.contains(handle.0)
    }

    pub fn id(&self, handle: ObjectHandle) -> Option<ObjectId> {
        self.id_of(handle)
    }

    pub fn by_id(&self, id: ObjectId) -> Option<ObjectHandle> {
        self.by_id.get(&id).copied()
    }

    pub fn objects(&self) -> impl Iterator<Item = ObjectHandle> + '_ {
        self.by_id.values().copied()
    }

    pub fn name(&self, handle: ObjectHandle) -> Option<Arc<str>> {
        self.name_of(handle)
    }

    pub fn parent(&self, handle: ObjectHandle) -> Option<Option<ObjectHandle>> {
        self.parent_link(handle)
    }

    pub fn parent_of(&self, handle: ObjectHandle) -> Option<ObjectHandle> {
        self.parent_link(handle).flatten()
    }

    pub fn is_root(&self, handle: ObjectHandle) -> Option<bool> {
        self.parent_link(handle).map(|parent| parent.is_none())
    }

    pub fn path(&self, handle: ObjectHandle) -> Option<String> {
        let mut segments: Vec<Arc<str>> = Vec::new();
        let mut current = Some(handle);
        while let Some(h) = current {
            segments.push(self.name_of(h)?);
            current = self.parent_link(h)?;
        }
        segments.reverse();
        Some(segments.join("/"))
    }

    pub fn lookup(&self, path: &str) -> Option<ObjectHandle> {
        let mut segments = path.split('/');
        let mut current = *self.roots.by_name.get(segments.next()?)?;
        for segment in segments {
            current = *self.children.get(&current)?.by_name.get(segment)?;
        }
        Some(current)
    }

    pub fn roots(&self) -> impl Iterator<Item = ObjectHandle> + '_ {
        self.roots.by_id.values().copied()
    }

    pub fn children(
        &self,
        handle: ObjectHandle,
    ) -> Option<impl Iterator<Item = ObjectHandle> + '_> {
        self.children
            .get(&handle)
            .map(|children| children.by_id.values().copied())
    }

    pub fn transform(&self, handle: ObjectHandle) -> Option<Transform> {
        self.store.get::<&Transform>(handle.0).ok().map(|t| *t)
    }

    pub fn set_transform(&mut self, handle: ObjectHandle, transform: Transform) -> bool {
        match self.store.get::<&mut Transform>(handle.0) {
            Ok(mut slot) => {
                *slot = transform;
                self.revision += 1;
                true
            }
            Err(_) => false,
        }
    }

    pub fn insert_component<C: Component>(&mut self, object: ObjectHandle, component: C) -> bool {
        let stored = !is_reserved::<C>()
            && self.contains(object)
            && self.store.insert_one(object.0, component).is_ok();
        if stored {
            self.revision += 1;
        }
        stored
    }

    pub fn has_component<C: Component>(&self, object: ObjectHandle) -> bool {
        self.store.get::<&C>(object.0).is_ok()
    }

    pub fn with_component<C: Component, R>(
        &self,
        object: ObjectHandle,
        f: impl FnOnce(&C) -> R,
    ) -> Option<R> {
        self.store
            .get::<&C>(object.0)
            .ok()
            .map(|component| f(&component))
    }

    pub fn with_component_mut<C: Component, R>(
        &mut self,
        object: ObjectHandle,
        f: impl FnOnce(&mut C) -> R,
    ) -> Option<R> {
        if is_reserved::<C>() {
            return None;
        }
        self.store
            .get::<&mut C>(object.0)
            .ok()
            .map(|mut component| f(&mut component))
    }

    pub fn remove_component<C: Component>(&mut self, object: ObjectHandle) -> Option<C> {
        if is_reserved::<C>() {
            return None;
        }
        let removed = self.store.remove_one::<C>(object.0).ok();
        if removed.is_some() {
            self.revision += 1;
        }
        removed
    }

    fn insert(
        &mut self,
        id: ObjectId,
        parent: Option<ObjectHandle>,
        name: &str,
    ) -> Result<ObjectHandle, SpawnError> {
        validate_name(name)?;
        if self.by_id.contains_key(&id) {
            return Err(SpawnError::DuplicateId(id));
        }
        if self.siblings_checked_result(parent)?.contains_name(name) {
            return Err(SpawnError::DuplicateName {
                parent,
                name: name.to_owned(),
            });
        }

        let shared: Arc<str> = Arc::from(name);
        let handle = ObjectHandle(self.store.spawn((
            IdTag(id),
            Name {
                value: Arc::clone(&shared),
            },
            ParentLink(parent),
            Transform::default(),
        )));
        self.by_id.insert(id, handle);
        self.children.insert(handle, Children::default());
        self.siblings_mut(parent).insert(id, shared, handle);
        self.revision += 1;
        Ok(handle)
    }

    fn id_of(&self, handle: ObjectHandle) -> Option<ObjectId> {
        self.store.get::<&IdTag>(handle.0).ok().map(|tag| tag.0)
    }

    fn name_of(&self, handle: ObjectHandle) -> Option<Arc<str>> {
        self.store
            .get::<&Name>(handle.0)
            .ok()
            .map(|name| Arc::clone(&name.value))
    }

    fn parent_link(&self, handle: ObjectHandle) -> Option<Option<ObjectHandle>> {
        self.store
            .get::<&ParentLink>(handle.0)
            .ok()
            .map(|link| link.0)
    }

    fn is_at_or_below(&self, candidate: ObjectHandle, ancestor: ObjectHandle) -> bool {
        let mut current = Some(candidate);
        while let Some(h) = current {
            if h == ancestor {
                return true;
            }
            current = self.parent_link(h).flatten();
        }
        false
    }

    fn siblings_checked_result(
        &self,
        parent: Option<ObjectHandle>,
    ) -> Result<&Children, SpawnError> {
        match parent {
            None => Ok(&self.roots),
            Some(p) => self.children.get(&p).ok_or(SpawnError::StaleParent(p)),
        }
    }

    fn siblings_checked(&self, parent: Option<ObjectHandle>) -> Option<&Children> {
        match parent {
            None => Some(&self.roots),
            Some(p) => self.children.get(&p),
        }
    }

    fn siblings_mut(&mut self, parent: Option<ObjectHandle>) -> &mut Children {
        match parent {
            None => &mut self.roots,
            Some(p) => self.children.entry(p).or_default(),
        }
    }
}

pub fn is_reserved_component<C: 'static>() -> bool {
    is_reserved::<C>()
}

fn is_reserved<C: 'static>() -> bool {
    let kind = TypeId::of::<C>();
    kind == TypeId::of::<Name>()
        || kind == TypeId::of::<Transform>()
        || kind == TypeId::of::<IdTag>()
        || kind == TypeId::of::<ParentLink>()
}

fn validate_name(name: &str) -> Result<(), SpawnError> {
    if name.is_empty() || name.contains('/') {
        return Err(SpawnError::InvalidName(name.to_owned()));
    }
    Ok(())
}
