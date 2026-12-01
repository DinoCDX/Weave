use super::*;

pub(crate) fn encode(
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

    let mut group_block = Writer::default();
    {
        let names: Vec<std::sync::Arc<str>> = world
            .group_names()
            .into_iter()
            .filter(|name| world.group_is_persistent(name))
            .collect();
        group_block.varint(names.len() as u64);
        for name in &names {
            group_block.varint(strings.intern(name));
            group_block.u8(1);
            let members: Vec<u64> = world
                .group_members(name)
                .into_iter()
                .filter(|handle| ordinal.contains_key(handle))
                .filter_map(|handle| world.id(handle).map(ObjectId::get))
                .collect();
            group_block.varint(members.len() as u64);
            for id in members {
                group_block.varint(id);
            }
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
        &group_block.buf,
    ))
}
