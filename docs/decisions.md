# Decisions

Only decisions still in force are listed. A decision that was replaced names its replacement. Each entry says where it is applied, so a later change knows what it affects.

## Process and toolchain

| ID | Decision | Applies to |
|---|---|---|
| D-01 | MIT or Apache-2.0 dual licence; LICENSE files at the root | repo |
| D-02 | Rust toolchain pinned in `rust-toolchain.toml` (currently 1.100.0). The workspace `rust-version` matches it. | build |
| D-04 | `hecs` pinned exactly (0.11.2) | weave-heart |
| D-77 | A benchmark is recorded only with its command and hardware. Entries are not edited after they are published; a new run is a new entry. | benchmarks.md |
| D-B1 | Benchmark results are written by `weave-bench`: append-only, one entry per ID, duplicate IDs refused, host information recorded automatically. Benchmarks record themselves through an environment variable; no command-line tool is added. | benchmarks.md, `crates/weave-bench` |
| D-E1 | The editor is built from Godot Engine's C++ editor (MIT), copied, edited and ported. Replaces the egui prototype and the gpui plan (D-05). | editor.md |

## Engine core (weave-heart)

| ID | Decision | Applies to |
|---|---|---|
| D-24, D-25, D-26 | Lifecycle stages: load, enable, ready, update, late update, disable, unload. Children unload before parents. Structural changes go through a command buffer applied at the frame boundary. | runtime |
| D-29 to D-35 | Scripts have per-attachment state. Registration by name. Read-back by type. | scripts |
| D-37 to D-41 | Services (Time, Input, Scene) are declared per script in the impl header. An undeclared use is a compile error. A panic in debug disables the script and reports it; release builds propagate. | services |
| D-42 to D-45 | Platform overrides keyed by Windows, Linux, Android. Applied once at first load. `keep_only` strips other platforms at build time. | platform |
| D-53 | Reserved components `Name`, `Transform`, `IdTag`, `ParentLink` cannot be replaced through the generic API. | world |
| D-60 to D-64 | Component derive: schema name and hash, field options, tuple and unit structs supported; generics and enums rejected with messages. | weave-macros |
| D-65 | Names are `Arc<str>`. | world |
| D-74 to D-76 | Script failure rule (see D-37 to D-41). | runtime |

## Renderer (weave-eye)

| ID | Decision | Applies to |
|---|---|---|
| D-80 | Backend: DX12 on Windows, Vulkan on Linux. Unproven on Windows. | backend |
| D-81, D-82 | Render graph with validated reads and writes; per-pass CPU and GPU timing. | graph |
| D-88 to D-90 | Shader hot reload keeps the last good pipeline on a failed edit; content-hash cache of up to eight pipelines. | shaders |
| D-91 | Batched and unbatched draw modes; batched is the default. | renderer |
| D-92, D-105 | Frustum culling against a per-mesh bounding radius. | renderer |
| D-96, D-97 | GPU timestamp queries with a three-slot readback ring. | gpu_timer |
| D-103 to D-105 | Procedural meshes, 32-bit indices, per-mesh bounding radius. | mesh |
| D-107 | Light helpers (key, flood, accent). | lights |
| D-109 to D-112 | Clustered lighting: 16 by 9 tiles by 16 exponential slices; conservative bounds. | cluster |
| D-113 | A light is listed only in clusters its sphere touches. | cluster |
| D-114 | Direct per-light path for four or fewer storage lights; clustered above. | renderer |
| D-115 | `LightPath` control: auto, direct, clustered. | renderer |
| D-116 | Shader reload rebuilds both variants together. | shaders |
| D-118 | Directional shadows from the first directional light: 2048 map, orthographic 44-unit box. | shadows |
| D-119 | Shadow switch; off costs nothing. | shadows |
| D-120 | Four hardware-filtered comparison taps. | shadows |
| D-R16 | Versioned batches skip the per-frame instance encode when nothing changed. | renderer |
| D-R17 | Shadow LOD chosen in light space. | cull |
| D-R18 | Shadow lookup skipped for surfaces facing away from the key light. | shader |
| D-H1 | Test models are downloaded, not committed (`scripts/fetch-test-models.sh`). | models.md |
| D-H2 | OBJ loader with polygon fan triangulation and computed normals. | obj |
| D-H3 | Hemisphere ambient replaces the constant term. | shader |
| D-H4, D-H7 | Screen-space AO at half resolution with a depth-aware blur. | AO |
| D-H5 | Frame layout declared once in `frame.wgsl`; a test checks shaders use it. | shaders |
| D-H8 | Ambient default 0.2. | camera |
| D-L1 | Baked AO stored per vertex (`Vertex::ao`), not as lightmaps. | bake |
| D-L3 | BVH with four-triangle leaves; any-hit and closest-hit queries. | bake |
| D-L4 | No quality tiers: every lighting feature is an independent toggle. | lighting.md |
| D-N1 | Triplanar normal mapping (no UVs or tangents needed). | normal maps |
| D-N3 | PNG decoding with the `image` crate, PNG only. | textures |
| D-N4 | Mip chain built on the CPU. | textures |
| D-N5 | Per-instance normal strength stored in the instance material. | instances |
| D-N6 | 64 cosine-weighted closest-hit rays per vertex with distance falloff. | bake |
| D-N10, D-N11 | Per-object normal maps in a texture array (64 layers); resampled to one size. | normal maps |

Superseded: D-N2 (one scene-wide normal map) by D-N10. The text scene format decisions (D-S1 to D-S13) are withdrawn by D-S19.

## Scene and object files (weave-loom)

| ID | Decision | Applies to |
|---|---|---|
| D-S19 | Binary `.wsc` and `.wobj`. Chunks of 64 KiB with CRC32. Distinct magic per kind. One format version, `1`, until the first release; no migration of pre-release files. Replaces the text format. | format, `docs/scene-format.md` |
| D-S20 | No command-line tool; scene editing happens in the editor. | tooling |
| D-S21 | Object extension `.wobj`. | format |
| D-S22 | Editor document: undoable edits identified by stable ID, each reverting exactly. | weaver-editor |
| D-S23 | Runtime despawn refuses loaded subtrees; rename keeps sibling names unique; detach removes the last script with a name. | runtime |
| D-S14, D-S15 | Validate, then apply, on load. A failed load changes nothing. | loader |
| D-S16 | Overrides change the file data before validation. | overrides |
| D-S17 | Reserved components cannot be registered as scene components. | registry |
| D-S18 | Fields-only overrides on instances (add and remove are not built). | overrides |

## Lighting and editor status

Lighting toggles are documented in `lighting.md`. The editor's status is in `checklist.md`.
