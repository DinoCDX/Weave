# glTF 2.0 and the asset import pipeline

## Why glTF

glTF 2.0 is the transmission format for 3D runtime assets. It is an ISO standard, ISO/IEC 12113:2022 (**checked**: the DIN listing of the standard's text, which quotes its section numbering). It is supported by all the major engines and tools, so it is the interchange format we import from Blender, Maya, and the rest of the asset ecosystem. Our rule: source assets come in as glTF (or FBX, through a converter), and the engine never reads glTF at run time. It reads its own cooked format.

## The data model (checked)

The Khronos quick reference (**checked**, Rev. 0119) describes the layers, bottom to top:

- **Buffers** hold raw binary, referenced by URI (external file, data URI, or the GLB binary chunk).
- **Buffer views** name a byte range of a buffer, with an optional stride (the bytes between consecutive elements, for interleaved data) and a target hint (vertex or index data).
- **Accessors** interpret a buffer view: component type (for example 32-bit float or unsigned 16-bit), element type (SCALAR, VEC3, MAT4), count, and optional min and max bounds.
- **Sparse accessors** store only the elements that differ from a base (indices plus replacement values). This is how morph targets and delta animation are stored compactly (**checked**, the quick reference's sparse example).
- **Meshes** are lists of primitives; each primitive names attribute accessors (POSITION, NORMAL, TANGENT, TEXCOORD_0, COLOR_0, JOINTS_0, WEIGHTS_0) and an index accessor.
- **Nodes** form a scene graph with local transforms; **skins** reference joints and inverse bind matrices; **animations** reference samplers (time and output accessors) and channels (target node and path).
- **Materials** reference textures through samplers (filtering and wrapping) and images.

The validator the Khronos group maintains checks the schema and the semantic rules. An importer that rejects invalid files early is simpler to trust than one that guesses.

## Extensions we will need

Each row is an extension the Khronos or vendor specifications define. Status is from the cited document or the Unity and PixiJS documentation that names them (**checked** unless noted).

| Extension | What it does | Scope | Our use |
|---|---|---|---|
| `KHR_mesh_quantization` | Vertex attributes stored as 8- or 16-bit integers (normalised or not) | per accessor | smaller vertices; the GPU reads them without expansion. Required for compact vertex formats. |
| `EXT_meshopt_compression` | Compresses buffer views with meshoptimizer's codecs; decoded from the buffer view | per buffer view; the whole glTF schema stays intact | the main mesh and animation compression on import (**checked**: the extension's own description and gltfpack's support) |
| `KHR_draco_mesh_compression` | Draco compression of mesh primitives | per mesh; cannot carry morph targets, point clouds, or non-triangle geometry (**checked**: the extension's limitations as stated in the meshopt pull-request discussion) | supported for import; meshopt is preferred for new content |
| `KHR_texture_basisu` | KTX 2.0 textures with Basis Universal supercompression (ETC1S or UASTC) | per texture | compressed textures in the cooked format (see below) |
| `EXT_texture_webp`, `EXT_texture_avif` | Alternative image formats | per image | import only |
| `KHR_materials_variants` | Named material sets selectable at run time | per primitive | variants (paint jobs, damage states) |
| `KHR_materials_clearcoat`, `KHR_materials_sheen`, `KHR_materials_specular`, `KHR_materials_transmission`, `KHR_materials_ior` | Extra PBR lobes and parameters beyond metallic-roughness | per material | extend the material model when the material pipeline needs them (`research/materials.md`) |
| `KHR_materials_unlit` | Unlit materials | per material | UI and debug |
| `KHR_texture_transform` | UV offset, rotation, scale per texture | per texture reference | tiling and atlases |
| `EXT_mesh_gpu_instancing` | Per-node instance attributes (translation, rotation, scale) | per node | instanced props and crowds (`research/animation/crowds-and-lod.md`) |
| `KHR_lights_punctual` | Point, spot and directional lights | scene | light import (`research/graphics/lighting-and-shadows.md`) |
| `EXT_structural_metadata` | Typed metadata tables attached to a model | per model | per-asset data (gameplay tags, LODs); defined in Unity's enumeration list only as a name we have not read in full (*memory* for the scope) |

The Unity glTFast and PixiJS documentation both state the practical rule: meshopt and Draco compress the file and are decoded at load, and quantisation stores small integers the GPU reads directly (**checked**). Textures are not compressed by the first two (**checked**, PixiJS: "None of the three compresses textures"); that is the job of `KHR_texture_basisu`.

## Textures

- **KTX 2.0** is the container, ratified by Khronos in April 2021 (**checked**: the Khronos ratification notice and the Phoronix report of it). It carries a GPU texture with its mip chain, in a format the GPU reads directly, and it supports supercompression.
- **Basis Universal** gives one compressed representation that transcodes at load to the best format the device supports (**checked**). Two modes: **ETC1S**, the smallest files (lower quality, suits colour), and **UASTC**, higher quality, suits normal maps and other non-colour data (**checked**, the Khronos press release and the extension's note).
- **The fallback rule** (**checked**, `KHR_texture_basisu` specification): when ASTC or BC7 is not available at run time, engines should transcode UASTC textures with non-colour data to uncompressed RGBA to avoid artifacts.

## The pipeline

Three stages, each with a clear output:

1. **Import** (source to canonical). Reads glTF or FBX, validates it, resolves every extension we support, and writes an intermediate representation with source-independent names. Rejects unknown required extensions with a message that names the extension.
2. **Cook** (canonical to runtime). For each asset: compresses meshes (quantisation, meshopt), builds the material parameter block, transcodes textures to the target formats (BC7 and BC5 on desktop, ASTC on mobile, per platform), writes mip chains, and records every dependency.
3. **Load** (runtime). Reads the cooked file. Only offsets and decoding; no parsing of JSON, no format conversion beyond what the GPU needs.

**Why three stages.** The import stage is where source formats are messy; the cook stage is where platform decisions happen; the load stage must be fast and boring. Mixing them makes each slower and harder to test.

## Content hashing

Each asset is identified by a hash of its content and its import settings (SHA-256 for the content, the settings serialised in a fixed order). The hash is the cache key: an unchanged source with unchanged settings is not re-cooked. This is the same rule as the schema hash in `weave-loom`, applied to assets.

A dependency graph records which assets a cooked asset uses. A texture change invalidates the materials that reference it, and the scenes that reference those materials.

## Validation and errors

- A required extension we do not support is an error, with the extension name and the asset path.
- An optional extension we do not support is a warning, and the fallback is used.
- Accessor bounds must match the data (a mismatch is an error; the glTF spec makes min and max required for position accessors).
- Limits: maximum vertex count per primitive, texture dimensions, and total memory per asset, checked during cook, not at load.

## Sketches

Accessor reading (the core of the import stage, sketch):

```rust
// Reads a float VEC3 accessor, honouring the buffer view stride (sketch of the glTF rule).
fn read_vec3(buf: &[u8], view: &BufferView, acc: &Accessor) -> Vec<[f32; 3]> {
    let stride = view.byte_stride.unwrap_or(12);        // tightly packed VEC3 f32 is 12 bytes
    let base = view.byte_offset + acc.byte_offset;
    (0..acc.count).map(|i| {
        let at = base + i * stride;
        [f32_at(buf, at), f32_at(buf, at + 4), f32_at(buf, at + 8)]
    }).collect()
}
```

Quantised position decode (sketch, for a normalised or scaled 16-bit position that the cook stage wrote):

```rust
// Decodes a 16-bit quantised position back to f32 in the node's space (sketch).
fn decode_position(q: [u16; 3], bounds: ([f32; 3], [f32; 3])) -> [f32; 3] {
    let (lo, hi) = bounds;
    std::array::from_fn(|i| lo[i] + (q[i] as f32 / 65535.0) * (hi[i] - lo[i]))
}
```

In practice the GPU decodes this in the vertex shader, so the CPU never expands the buffer.

Content hash (sketch):

```rust
// Cache key: SHA-256 over the source bytes and the settings serialised in a fixed order.
fn asset_key(source: &[u8], settings: &ImportSettings) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(source);
    h.update(settings.canonical_bytes());   // field order fixed, not hash-map order
    h.finalize().into()
}
```

## Where we stand

- The glTF import path does not exist. Test models are loaded by a hand-written OBJ loader (`obj.rs`, `docs/models.md`). That is adequate for the test models and nothing more.
- The scene and object formats (`weave-loom`) are the runtime formats; they have schema hashes and checksums, and no asset references yet.
- There is no cook stage, no KTX2 or Basis path, and no content hashing for assets.

## What we take

1. **Import to canonical, cook to runtime, load to GPU**, as three separate stages with their own tests (import tests against the Khronos sample models; cook tests against golden outputs; load tests that the GPU buffers match the cooked bytes).
2. **Support order.** Core accessors, buffer views and strides, and sparse accessors first (required for correct glTF). Then `KHR_mesh_quantization`, `EXT_meshopt_compression`, `KHR_texture_basisu`, and `EXT_mesh_gpu_instancing`. `KHR_draco_mesh_compression` only when a source asset needs it.
3. **Content hashing** as the cache key from the first version of the cook stage.
4. **A dependency graph** recorded in the cooked output.
5. **The fallback rules** exactly as the specifications state them: required versus used extensions, and UASTC transcode for non-colour data.
6. **Golden tests** using the Khronos sample models (the glTF sample asset repository) for import, with each sample's expected accessor counts and bounds recorded.
