use super::*;

pub(crate) struct ComponentData {
    pub(crate) at: usize,
    pub(crate) entry: usize,
    pub(crate) values: Vec<(String, Value)>,
}

pub(crate) struct Node {
    pub(crate) at: usize,
    pub(crate) id: u64,
    pub(crate) name: String,
    pub(crate) parent: Option<u64>,
    pub(crate) transform: Option<Transform>,
    pub(crate) components: Vec<ComponentData>,
    pub(crate) scripts: Vec<(usize, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Override {
    pub path: String,
    pub component: String,
    pub fields: Vec<(String, Value)>,
}

pub(crate) fn to_nodes(
    file: File,
    registry: &SceneRegistry,
) -> Result<(Vec<Node>, Vec<GroupRecord>), SceneError> {
    let groups = file.groups;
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
    Ok((nodes, groups))
}

pub(crate) fn apply_overrides(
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

pub(crate) struct Prepared {
    pub(crate) at: usize,
    pub(crate) id: u64,
    pub(crate) name: String,
    pub(crate) parent: Option<u64>,
    pub(crate) transform: Option<Transform>,
    pub(crate) appliers: Vec<(usize, Applier)>,
    pub(crate) scripts: Vec<(usize, String)>,
}

pub(crate) fn validate_and_decode(
    nodes: Vec<Node>,
    groups: &[GroupRecord],
    registry: &SceneRegistry,
    runtime: &Runtime,
    keep_ids: bool,
    root_parent: Option<ObjectHandle>,
) -> Result<Vec<Prepared>, SceneError> {
    let file_ids: HashSet<u64> = nodes.iter().map(|n| n.id).collect();
    let mut group_names: HashSet<&str> = HashSet::new();
    for group in groups {
        weave_heart::validate_group_name(&group.name).map_err(|e| SceneError::Format {
            section: "groups",
            offset: 0,
            reason: e.to_string(),
        })?;
        if !group_names.insert(group.name.as_str()) {
            return Err(SceneError::Format {
                section: "groups",
                offset: 0,
                reason: format!("the group {} is listed twice", group.name),
            });
        }
        for member in &group.members {
            if !file_ids.contains(member) {
                return Err(SceneError::Format {
                    section: "groups",
                    offset: 0,
                    reason: format!(
                        "the group {} lists object {member}, which the file does not contain",
                        group.name
                    ),
                });
            }
        }
    }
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

pub(crate) fn apply(
    prepared: Vec<Prepared>,
    groups: &[GroupRecord],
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
    for group in groups {
        runtime
            .create_group(&group.name)
            .map_err(|error| SceneError::World {
                at: 0,
                reason: error.to_string(),
            })?;
        for member in &group.members {
            let handle = by_file_id
                .get(member)
                .copied()
                .ok_or_else(|| SceneError::World {
                    at: 0,
                    reason: format!(
                        "the group {} lists object {member}, which was not created",
                        group.name
                    ),
                })?;
            runtime
                .join_group(handle, &group.name)
                .map_err(|error| SceneError::World {
                    at: 0,
                    reason: error.to_string(),
                })?;
        }
        if group.persistent {
            runtime
                .set_group_persistent(&group.name, true)
                .map_err(|error| SceneError::World {
                    at: 0,
                    reason: error.to_string(),
                })?;
        }
    }
    Ok(roots)
}

pub(crate) fn load_nodes(
    bytes: &[u8],
    magic: [u8; 4],
    expected: &'static str,
    registry: &SceneRegistry,
) -> Result<(Vec<Node>, Vec<GroupRecord>), SceneError> {
    to_nodes(decode(bytes, magic, expected)?, registry)
}
