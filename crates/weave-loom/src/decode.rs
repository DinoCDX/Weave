use super::*;

pub(crate) struct File {
    pub(crate) schemas: Vec<(String, u64, Vec<String>)>,
    pub(crate) objects: Vec<RawObject>,
    pub(crate) groups: Vec<GroupRecord>,
}

pub(crate) struct GroupRecord {
    pub(crate) name: String,
    pub(crate) persistent: bool,
    pub(crate) members: Vec<u64>,
}

pub(crate) struct RawObject {
    pub(crate) id: u64,
    pub(crate) parent: u64,
    pub(crate) name: String,
    pub(crate) transform: Transform,
    pub(crate) components: Vec<(usize, Vec<(String, Value)>)>,
    pub(crate) scripts: Vec<String>,
}

pub(crate) fn decode(
    data: &[u8],
    magic: [u8; 4],
    expected: &'static str,
) -> Result<File, SceneError> {
    if data.len() < HEADER_LEN {
        return Err(SceneError::Format {
            section: "header",
            offset: data.len(),
            reason: "the file is shorter than its header".to_owned(),
        });
    }
    let found: [u8; 4] = data[0..4].try_into().map_err(|_| SceneError::Format {
        section: "header",
        offset: 0,
        reason: "the file is shorter than its header".to_owned(),
    })?;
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
    let schema_hash =
        u64::from_le_bytes(data[8..16].try_into().map_err(|_| SceneError::Format {
            section: "header",
            offset: 8,
            reason: "the schema hash is cut short".to_owned(),
        })?);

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
    let groups_payload = read_section(data, records[3].1, records[3].2, "groups")?;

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
    let mut groups = Vec::new();
    {
        let mut g = Reader::new(&groups_payload);
        let group_count = g
            .count(groups_payload.len())
            .map_err(|e| format_error("groups", e))?;
        for _ in 0..group_count {
            let index = g.varint().map_err(|e| format_error("groups", e))?;
            let name =
                string_at(&strings, index, g.offset()).map_err(|e| format_error("groups", e))?;
            let persistent = match g.u8().map_err(|e| format_error("groups", e))? {
                0 => false,
                1 => true,
                other => {
                    return Err(SceneError::Format {
                        section: "groups",
                        offset: g.offset(),
                        reason: format!("persistence flag {other} is neither 0 nor 1"),
                    });
                }
            };
            let member_count = g
                .count(groups_payload.len())
                .map_err(|e| format_error("groups", e))?;
            let mut members = Vec::with_capacity(member_count);
            for _ in 0..member_count {
                members.push(g.varint().map_err(|e| format_error("groups", e))?);
            }
            groups.push(GroupRecord {
                name,
                persistent,
                members,
            });
        }
        if !g.is_done() {
            return Err(SceneError::Format {
                section: "groups",
                offset: g.offset(),
                reason: "unexpected bytes after the last group".to_owned(),
            });
        }
    }
    Ok(File {
        schemas,
        objects,
        groups,
    })
}
