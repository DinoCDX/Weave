# Scene (.wsc) and object (.wobj) files

Both are binary. Each has its own magic, so the wrong kind of file is refused before anything is read. The layout follows plan Section 11.3: a header, an index of records, and payloads in 64 KiB chunks with checksums.

- **`.wsc`, scene.** A whole world: every root object and everything under it. Loaded with its stable object IDs, so the same IDs and paths come back. Magic `WSCN`.
- **`.wobj`, object.** One object and its subtree, saved as a reusable template. Loaded as fresh copies under a parent, with new IDs assigned by the runtime (or, for undo, the original IDs). Magic `WOBJ`.

## Layout

```
header   magic(4) | format_version u16 | algorithm u8 | flags u8 | schema_hash u64     (16 bytes)
index    count u32 | per section: id u64 | tier u8 | offset u64 | length u32
sections schemas (id 1), strings (id 2), objects (id 3), in that order
chunks   each section is split into 64 KiB chunks; each chunk is followed by its CRC32
```

- `algorithm` is 0 (none). Encryption is plan Section 11.2 and is not built.
- `flags` bit 0 means chunk checksums are present. Both formats always set it.
- `schema_hash` is FNV-1a 64 of the schema section. A file that was written against a different component set is detected before any object is read.
- **schemas**: the components the writer knew, each with its name, schema hash, and field names. The loader matches them to the build by name and hash.
- **strings**: every name and key, stored once and referenced by index.
- **objects**: per object, in parent-before-child order: its ID, parent index, name, transform (ten little-endian floats), then its components (schema index and typed fields) and its script names.

Numbers are LEB128 varints, signed numbers are zigzag encoded, floats are raw little-endian bits, so values round-trip exactly.

Value types: nothing, bool, integer, float, double, text, float list, text list.

## Sizes

On a 2,000-object scene (benchmarks.md, C-002), the current `.wsc` is 101,146 bytes; save takes 0.73 ms and load 2.39 ms.

## Errors

- `Magic`: the file is the other kind, or not a file of this format.
- `Version`: the format version is newer than this build.
- `Checksum`: a chunk fails its CRC. The section and chunk index are named.
- `Format`: the section is malformed at a byte offset, or the data ends early.
- `UnknownComponent`, `UnknownScript`: the build does not register the name. The object number is named.
- `SchemaChanged`: a component's fields changed since the file was written.
- `Decode`: the values do not fit the component.
- `World`: a parent is missing, a name is duplicated, or an ID repeats.
- `UnnamedScript`: a script was attached by type, so it cannot be saved.
- `Extension`: the path does not end in `.wsc` or `.wobj`.
- `Io`: a read or write failed.

## Guarantees

- **A failed load changes nothing.** Every check runs before any object is created: magic, version, checksums, schema, names, IDs, parents, sibling uniqueness, component values, and script names.
- **Writes are atomic.** The file is written to a `.tmp` name, then renamed.
- **Saving is deterministic.** Saving a loaded scene gives the same bytes.

## Overrides on object instances

An instance can change fields on any object in its subtree. An override names the object by its path relative to the instance root (`""` is the root, `"panel"` a child), the component, and the fields to change. Overrides are applied to the file's data before anything is built, so they follow the same checks as the template.

```rust
let overrides = [Override {
    path: "panel".to_owned(),
    component: "Speed".to_owned(),
    fields: vec![("value".to_owned(), Value::Double(2.0))],
}];
let instance = weave_loom::instantiate_object_with(&bytes, &registry, &mut runtime, Some(parent), &overrides)?;
```

Instancing with an override has not been re-measured on the binary format yet (see benchmarks.md, Removed).

## Using it

```rust
let mut registry = weave_loom::SceneRegistry::new();
registry.register::<Health>()?;
registry.register::<weave_heart::PlatformOverride>()?;

let mut runtime = weave_heart::Runtime::new();
runtime.register_script::<(), Door, _>("Door", || Door)?;

weave_loom::write_scene_file(Path::new("level.wsc"), &runtime, &registry)?;
let roots = weave_loom::read_scene_file(Path::new("level.wsc"), &registry, &mut runtime)?;

weave_loom::write_object_file(Path::new("crate.wobj"), &runtime, &registry, root)?;
let copy = weave_loom::read_object_file(Path::new("crate.wobj"), &registry, &mut runtime, Some(parent))?;
```

## Limits

- Schema changes are errors. Migrations between versions are not built.
- Overrides change fields only. They cannot add or remove components, or change an object's name or transform.
- Encryption (plan Section 11.2) is not built.
- A load into a runtime that already has objects with the same IDs is refused. Loading into a fresh runtime is the normal case.
