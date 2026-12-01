use super::*;

pub const SCENE_EXTENSION: &str = "wsc";

pub const OBJECT_EXTENSION: &str = "wobj";

pub(crate) const SCENE_MAGIC: [u8; 4] = *b"WSCN";

pub(crate) const OBJECT_MAGIC: [u8; 4] = *b"WOBJ";

pub(crate) const FORMAT_VERSION: u16 = 1;

pub(crate) const ALGORITHM_NONE: u8 = 0;

pub(crate) const FLAG_CHUNK_CRC: u8 = 1;

pub(crate) const HEADER_LEN: usize = 16;

pub(crate) const SECTION_SCHEMAS: u64 = 1;

pub(crate) const SECTION_STRINGS: u64 = 2;

pub(crate) const SECTION_OBJECTS: u64 = 3;

pub(crate) const SECTION_GROUPS: u64 = 4;

pub(crate) const SECTION_NAMES: [(u64, &str); 4] = [
    (SECTION_SCHEMAS, "schemas"),
    (SECTION_STRINGS, "strings"),
    (SECTION_OBJECTS, "objects"),
    (SECTION_GROUPS, "groups"),
];

pub(crate) const RESERVED_NAMES: [&str; 4] = ["Name", "Transform", "IdTag", "ParentLink"];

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

pub(crate) fn format_error(section: &'static str, error: CodecError) -> SceneError {
    SceneError::Format {
        section,
        offset: error.offset,
        reason: error.reason,
    }
}

pub(crate) fn chunked_len(len: usize) -> usize {
    len + 4 * len.div_ceil(CHUNK)
}

pub(crate) fn assemble(
    magic: [u8; 4],
    schemas: &[u8],
    strings: &[u8],
    objects: &[u8],
    groups: &[u8],
) -> Vec<u8> {
    let index_len = 4 + SECTION_NAMES.len() * (8 + 1 + 8 + 4);
    let mut offset = HEADER_LEN + index_len;
    let sections = [
        (SECTION_SCHEMAS, schemas),
        (SECTION_STRINGS, strings),
        (SECTION_OBJECTS, objects),
        (SECTION_GROUPS, groups),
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

pub(crate) fn read_section(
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
        let stored =
            u32::from_le_bytes(
                data[end..end + 4]
                    .try_into()
                    .map_err(|_| SceneError::Format {
                        section: "chunk",
                        offset: end,
                        reason: "the file ends inside a checksum".to_owned(),
                    })?,
            );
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
