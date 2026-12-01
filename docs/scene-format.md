# Scene (.wsc) and object (.wobj) files: specification

Both files share one container. A scene holds a forest of objects. An object file holds one object and its subtree. The format is version 1. It has not been released, so it can change freely until the first release; the rules after release are at the end.

Code (`crates/weave-loom/src`): `format.rs` (header, sections, chunks, errors), `registry.rs` (component schemas and the string table), `values.rs` (value and transform encodings), `encode.rs` (saving), `decode.rs` (reading the bytes into a checked structure), `apply.rs` (validation and applying to the world), `codec.rs` (varints, floats, checksums), and `lib.rs` (the public functions). The robustness tests cut a valid file at every length and apply two thousand seeded random mutations to it; both are in `tests.rs`. The conformance test `a_saved_scene_matches_the_documented_layout_byte_for_byte_in_its_structure` checks a saved file against this document.

## Container

All integers are little-endian unless stated. A file is a 16-byte header, a section index, then the four section payloads, in order.

### Header (16 bytes)

| Offset | Size | Field | Value |
|---|---|---|---|
| 0 | 4 | magic | `WSCN` for a scene, `WOBJ` for an object |
| 4 | 2 | version | `1` |
| 6 | 1 | algorithm | `0` (none; no compression in version 1) |
| 7 | 1 | flags | `1` (every chunk is followed by a CRC32) |
| 8 | 8 | schema hash | FNV-1a 64 of the schemas section payload (unchunked) |

A reader refuses a different magic (wrong kind of file), a different version, an algorithm other than 0, and flags other than 1.

### Section index

| Offset | Size | Field |
|---|---|---|
| 16 | 4 | section count, always `4` |

Then four records of 21 bytes each:

| Size | Field |
|---|---|
| 8 | section id: `1` schemas, `2` strings, `3` objects, `4` groups |
| 1 | tier, always `0` |
| 8 | offset of the section's first chunk, from the start of the file |
| 4 | payload length in bytes, before chunk checksums are added |

Sections are listed in id order, and each section starts where the previous one's stored bytes end. A reader checks the order, the offsets, and that the file ends where the last section ends.

### Chunks

A payload is split into chunks of 64 KiB (`CHUNK`, the last one may be shorter). Each chunk is stored as its bytes followed by the CRC32 of those bytes (IEEE polynomial, little-endian). The stored length of a section is `length + 4 * ceil(length / 65536)`. A failed CRC reports the section name and the chunk number.

## Encodings inside the payloads

- **Varint**: unsigned LEB128, seven bits per byte, low bits first.
- **Signed**: zig-zag encoding of an `i64`, then varint.
- **u64**: eight bytes, little-endian. Used for the schema hash and for the same-width fields in the index.
- **f32 and f64**: the IEEE bit pattern, little-endian. Floats are stored by bit pattern, so `-0.0` and `NaN` payloads survive.
- **Bytes and strings**: a varint length, then the bytes. Text is UTF-8; a reader refuses invalid UTF-8.
- **String index**: a varint index into the strings section.

## Schemas section (id 1)

- count (varint), then for each component schema:
  - name (string index, varint);
  - schema hash (u64);
  - field count (varint);
  - each field name (string index, varint).

Field order is the registry's order. A schema's hash is the registry's hash of its name and field kinds.

## Strings section (id 2)

- count (varint), then each string as bytes (varint length, then UTF-8).

Every name, key, and script name in the other sections is an index into this table. A string appears once.

## Objects section (id 3)

- count (varint), then one record per object, in pre-order (a parent always comes before its children). Each record:
  - object id (varint): the stable `ObjectId`; kept across save and load;
  - parent (varint): `0` for a root, otherwise the file position of the parent plus one;
  - name (string index);
  - transform: a flags byte, then the parts that differ from the default, each as three or four f32 values:
    - bit 1: translation `[0, 0, 0]` differs (the bits differ, so `-0.0` counts);
    - bit 2: rotation differs from `[0, 0, 0, 1]`;
    - bit 4: scale differs from `[1, 1, 1]`;
    - other bits are an error;
  - component count (varint), then for each component:
    - schema index (varint, the position in the schemas section);
    - value count (varint), then each value as a key (string index) and a tagged value (below);
  - script count (varint), then each script name (string index), in attachment order.

Values have a one-byte tag, then the payload:

| Tag | Kind | Payload |
|---|---|---|
| 0 | nothing | none |
| 1 | bool | one byte, 0 or 1 |
| 2 | int | signed varint |
| 3 | float | f32 |
| 4 | double | f64 |
| 5 | text | bytes |
| 6 | float list | count (varint), then f32 values |
| 7 | text list | count (varint), then bytes values |

## Groups section (id 4)

- count (varint), then one record per persistent group:
  - name (string index);
  - persistence flag (one byte, `1`);
  - member count (varint), then each member's object id (varint), in id order.

Only persistent groups are written. A runtime-only membership is never saved. A group with no members is still written if it is persistent, because its name is part of the state.

## Loading rules

1. Every structural check runs before anything is applied: header, index, chunk CRCs, schema hash, schema names and hashes against the running registry, string indices, object parents, group names, group members.
2. Only then is the world changed: objects are created in file order with their ids (for a scene load) or fresh ids (for an object instance), then components, transforms, scripts, and finally groups.
3. A failure at step 1 changes nothing. A failure during step 2 is reported with the object or group it refers to.

Errors name the section, the chunk or offset, and the object where that applies. A changed component schema is refused, with the component name and the expected and found hashes.

## Overrides on object instances

Overrides are applied at load time through the API (`Override { path, component, fields }`). They are not stored in files yet. Storing them keyed by object id, with additions and removals, depends on the instance model in `research/components/` (phase 2), so it is the next format change after that model exists.

## Guarantees

- A saved file loads to a world that saves back to the same bytes (tested on 2,000 objects).
- Object ids survive a round trip; an object instance gets fresh ids.
- Floats keep their exact bits, including `-0.0`.
- A corrupted byte is reported with its section and chunk; a truncated file is a format error, not a panic.
- A save with an unnamed script is refused, because an unnamed attachment cannot be restored.

## Sizes

On the development VM (C-002, recorded before groups were added), a 2,000-object scene is about 101 KB and saves in 0.73 ms and loads in 2.39 ms. The group section adds one byte for an empty table. Compression is not used in version 1: it would add a decoder dependency and the saving is unmeasured on real content. Decide after a measurement on real scenes, before the first release.

## Versioning and compatibility

Before release (now): there is one version, `1`. The layout may change without a migration, and the sample files are regenerated, not converted.

After release:

1. Any change to the byte layout, a section id, or a value tag bumps the version. The reader refuses other versions by number.
2. Schema changes to components are handled by migration functions registered per component, not by the file version, so a component can change without a new file version.
3. Compression, if added, is a new algorithm id in the header, and old files keep algorithm `0`.
4. The conformance test is updated in the same change as the layout, and the old version's reader stays in the test suite until the version is retired.

## Limits

- A string is at most the length a varint can hold; in practice, the file size is the limit.
- The object count and the component count per object are limited by the file's size and by `u32` section lengths (4 GiB per section).
- A scene is refused at load if its object graph has a cycle (a parent that is its own descendant).
