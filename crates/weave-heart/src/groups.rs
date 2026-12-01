use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use crate::object::ObjectId;

pub const MAX_GROUP_NAME: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupError {
    StaleObject,
    EmptyName,
    NameTooLong(usize),
    PaddedName,
    Unknown(String),
}

impl fmt::Display for GroupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleObject => write!(f, "the object no longer exists"),
            Self::EmptyName => write!(f, "a group needs a name"),
            Self::NameTooLong(len) => write!(
                f,
                "a group name is at most {MAX_GROUP_NAME} bytes, this one is {len}"
            ),
            Self::PaddedName => write!(f, "a group name cannot start or end with a space"),
            Self::Unknown(name) => write!(f, "there is no group named {name}"),
        }
    }
}

impl std::error::Error for GroupError {}

#[derive(Default)]
struct Entry {
    members: BTreeSet<ObjectId>,
    persistent: bool,
}

#[derive(Default)]
pub(crate) struct Groups {
    entries: BTreeMap<Arc<str>, Entry>,
    of: BTreeMap<ObjectId, BTreeSet<Arc<str>>>,
}

pub fn validate_group_name(name: &str) -> Result<(), GroupError> {
    if name.is_empty() {
        return Err(GroupError::EmptyName);
    }
    if name.len() > MAX_GROUP_NAME {
        return Err(GroupError::NameTooLong(name.len()));
    }
    if name.trim() != name {
        return Err(GroupError::PaddedName);
    }
    Ok(())
}

impl Groups {
    pub(crate) fn join(&mut self, id: ObjectId, name: &str) -> Result<bool, GroupError> {
        validate_group_name(name)?;
        let key: Arc<str> = Arc::from(name);
        let entry = self.entries.entry(key.clone()).or_default();
        let added = entry.members.insert(id);
        if added {
            self.of.entry(id).or_default().insert(key);
        }
        Ok(added)
    }

    pub(crate) fn ensure(&mut self, name: &str) -> Result<bool, GroupError> {
        validate_group_name(name)?;
        let key: Arc<str> = Arc::from(name);
        if self.entries.contains_key(name) {
            return Ok(false);
        }
        self.entries.insert(key, Entry::default());
        Ok(true)
    }

    pub(crate) fn leave(&mut self, id: ObjectId, name: &str) -> bool {
        let Some(entry) = self.entries.get_mut(name) else {
            return false;
        };
        if !entry.members.remove(&id) {
            return false;
        }
        if let Some(groups) = self.of.get_mut(&id) {
            groups.retain(|g| g.as_ref() != name);
            if groups.is_empty() {
                self.of.remove(&id);
            }
        }
        true
    }

    pub(crate) fn forget(&mut self, id: ObjectId) {
        if let Some(names) = self.of.remove(&id) {
            for name in names {
                if let Some(entry) = self.entries.get_mut(&name) {
                    entry.members.remove(&id);
                }
            }
        }
    }

    pub(crate) fn is_member(&self, id: ObjectId, name: &str) -> bool {
        self.entries
            .get(name)
            .is_some_and(|e| e.members.contains(&id))
    }

    pub(crate) fn groups_of(&self, id: ObjectId) -> Vec<Arc<str>> {
        self.of
            .get(&id)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub(crate) fn members(&self, name: &str) -> Vec<ObjectId> {
        self.entries
            .get(name)
            .map(|e| e.members.iter().copied().collect())
            .unwrap_or_default()
    }

    pub(crate) fn names(&self) -> Vec<Arc<str>> {
        self.entries.keys().cloned().collect()
    }

    pub(crate) fn set_persistent(
        &mut self,
        name: &str,
        persistent: bool,
    ) -> Result<bool, GroupError> {
        let entry = self
            .entries
            .get_mut(name)
            .ok_or_else(|| GroupError::Unknown(name.to_owned()))?;
        let changed = entry.persistent != persistent;
        entry.persistent = persistent;
        Ok(changed)
    }

    pub(crate) fn is_persistent(&self, name: &str) -> bool {
        self.entries.get(name).is_some_and(|e| e.persistent)
    }
}
