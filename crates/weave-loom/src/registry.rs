use super::*;

pub(crate) struct Entry {
    pub(crate) name: &'static str,
    pub(crate) hash: u64,
    pub(crate) fields: &'static [FieldSchema],
    pub(crate) save: Saver,
    pub(crate) decode: Decoder,
    pub(crate) remove: Remover,
}

#[derive(Default)]
pub struct SceneRegistry {
    pub(crate) entries: Vec<Entry>,
}

#[derive(Default)]
pub(crate) struct StringTable {
    pub(crate) index: HashMap<String, u64>,
    pub(crate) list: Vec<String>,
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

    pub(crate) fn find(&self, name: &str) -> Option<(usize, &Entry)> {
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

impl StringTable {
    pub(crate) fn intern(&mut self, text: &str) -> u64 {
        if let Some(&index) = self.index.get(text) {
            return index;
        }
        let index = self.list.len() as u64;
        self.list.push(text.to_owned());
        self.index.insert(text.to_owned(), index);
        index
    }
}
