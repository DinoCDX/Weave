# Checklist

Status key: [x] done, [ ] remaining. Each item names where it is tested or measured. Items marked *verify* need a measurement or run on hardware we do not have here.

## Engine core (weave-heart)

- [x] Object world: stable IDs, names, parent/child, paths, subtree and depth queries (tests: `tests/`, model test with 40 seeds)
- [x] Revision counter for every successful mutation (test: `editor_queries`)
- [x] Components: derive macro, schema name and hash, typed fields, reserved components
- [x] Scripts: registration by name, attach, detach, per-attachment state
- [x] Lifecycle: load, enable, ready, update, late update, disable, unload, with command buffer
- [x] Services declared per script, compile-time checked
- [x] Platform overrides (Windows, Linux, Android keys)
- [x] Heart benchmark recorded (B-001)
- [ ] Component value overrides per platform (waits on file format)
- [ ] Reusable object overrides beyond fields (add or remove components)
- [ ] Schema migrations
- [ ] Multi-thread scheduling of systems (no parallel systems yet)

## Renderer (weave-eye)

- [x] wgpu backend, render graph with validation and per-pass GPU timing
- [x] Shader hot reload with fallback to the last good pipeline
- [x] Batched instancing, frustum culling, GPU culling, Hi-Z occlusion (two-phase), discrete LOD
- [x] Directional shadows: one cascade, PCF 4-tap, shadow cache, LOD from light space
- [x] Clustered lighting and a direct path for few lights
- [x] Screen-space AO (half resolution, 8 samples, depth-aware blur)
- [x] Per-vertex baked AO (BVH, 64 closest-hit rays with falloff)
- [x] Hemisphere ambient, metal environment reflection (not image-based)
- [x] Triplanar normal maps, per-object layers in a texture array (64 maximum)
- [x] Dynamic resolution with upscale
- [x] Offscreen mode (renderer draws into a texture the host displays)
- [ ] Physically based materials: a material asset type and inspector editing
- [ ] Image-based lighting (prefiltered environment map, split-sum)
- [ ] Cascaded shadow maps (4 cascades) and point or spot shadows
- [ ] Soft shadows that widen with distance (PCSS)
- [ ] GTAO to replace the current SSAO
- [ ] Mesh component: objects currently have no geometry; the editor draws cubes
- [ ] Meshlets or cluster LOD for dense geometry
- [ ] Vegetation: instanced grass with wind and distance LOD
- [ ] Global illumination: probes first
- [ ] Bloom and auto exposure
- [ ] Baked lightmaps (needs UVs and a lightmap bake)
- [ ] Ray-traced tier, on hardware with ray tracing (not tested; no such GPU here)
- [ ] Windows DX12 path run on hardware (type-checked only)
- [ ] Measured real-GPU numbers for each change (only one data point so far: B-001)

## Scene and object files (weave-loom)

- [x] Binary `.wsc` and `.wobj`, format v2, chunked CRC32, string table, schema hash
- [x] Validate-then-apply loading: a failed load changes nothing
- [x] Overrides on object instances (fields only)
- [x] Scripts recorded by name; platform override scripts not written twice
- [x] Stable IDs; restore with original IDs for undo
- [ ] Materials and textures referenced from scenes
- [ ] Mesh references
- [ ] Schema migrations
- [ ] Compression of large sections (evaluate LZ4 or zstd against load time)
- [ ] Encryption (plan 11.2, not started)

## Editor

- [x] Document model: undoable spawn, delete, duplicate, rename, reparent, transform, fields, components, scripts
- [x] Undo and redo verified byte-for-byte against the scene file
- [x] Fuzzy matcher and ranking (tests)
- [x] Autocomplete ranking and Rust tokeniser (tests)
- [x] Removed the earlier egui prototype (it was not Godot-like; the new editor starts from Godot's source)
- [ ] Base: copy Godot's editor (MIT, see `editor.md`), strip unused parts
- [ ] Scene dock, FileSystem dock, Inspector, Output dock, script editor, viewport with gizmos
- [ ] Viewport rendering through the renderer's offscreen output
- [ ] Material editor and material assets
- [ ] Build step that compiles scripts and reports errors
- [ ] Project settings and a project file

## Process and quality

- [x] Clippy with `-D warnings` on all targets
- [x] Workspace tests (233)
- [ ] CI run on GitHub (Linux and Windows jobs written; not yet run)
- [ ] Windows build run on hardware
- [ ] Android build (not started)
- [ ] A benchmark runner that writes a results file (today results are copied by hand)

## Research tracks (from `research/`)

Each item is a question to settle by measurement or a source read, not a feature. It becomes a feature item once a decision is recorded.

- [ ] Probe grid against a surface cache for indirect light, on the GTX 1050 (`research/rendering.md` 5, 9a; open question 1)
- [ ] Far-distance grass: the authored-texture replacement against impostors from our renders (`research/recent.md`, `games.md`; open question 2)
- [ ] Cluster data layout for dense meshes, without mesh shaders on Pascal (`research/recent.md`; open question 4)
- [ ] Dirty-chunk simulation for destructible or material-simulated worlds (`research/games.md`, Noita)
- [ ] State hash per frame and a desync-style report for the heart (`research/games.md`, Factorio)
- [ ] Floating origin in the coordinate rules before worlds grow (`research/games.md`, Kerbal Space Program)
- [ ] Cascaded shadows with the PSSM split, then soft-shadow options (`research/gpu-gems.md`, GPU Gems 2 ch. 17 and GPU Gems 3 ch. 8, 10)
- [ ] Temporal upscaler with FSR-class quality on the GTX 1050, after dynamic resolution (`research/recent.md`)
- [ ] Neural material decoder: a measured subset on the GTX 1050 (`research/recent.md`, open question 5 and 6)
- [ ] Work graphs on Windows GPUs that report support (`research/recent.md`)

## Core-mechanics research tracks (from `research/core/`)

Questions to settle by reading the code or measuring. Each becomes a feature item once a decision is recorded.

- [ ] Read `weave-heart`'s tick: is it a fixed timestep with an accumulator? Confirm determinism rules 1 to 4 in `loop-and-time.md` with a test
- [ ] Per-tick state hash in the heart, used for replay tests and as the future desync check
- [ ] Frame-time clamp with a counter in the Output dock (spiral-of-death protection)
- [ ] Churn benchmark: add and remove components per tick, before scripts make churn common (`data-and-memory.md`)
- [ ] Rule: no allocation in the tick except from a world-owned arena or pool (check current code first)
- [ ] Physics crate with sequential impulses, warm starting, and contact IDs (`physics.md`)
- [ ] Fixed-seed network simulator for future netcode tests (`networking.md`)
- [ ] Skeleton and linear blend skinning, then inertialization for transitions (`animation.md`, phase 1)
- [ ] Schema migrations before the first public scene format (`scripting-and-tooling.md`)
- [ ] Asset import step with content hashes, before materials (`scripting-and-tooling.md`)
- [ ] Lock-free command queue to an audio thread, with simulation events tagged by tick (`audio.md`)

## Scripting and shadow research tracks (from `research/scripting/` and `research/graphics/`)

- [ ] Benchmark three scripts (movement, event-heavy, hostile) on Lua 5.4 and WebAssembly; record the decision (`research/scripting/plan.md`)
- [ ] Native Rust script reload at the frame boundary, with rollback on failure, tested by 1,000 reloads against a state hash
- [ ] Instruction budget and memory limit per script per tick, with overruns reported in the Output dock
- [ ] Command-buffer writes for untrusted scripts; capability lists for mods, deny by default, logged
- [ ] Stable-ID handles with a generation counter before scripts can delete objects
- [ ] Behaviour tree as the first AI system, with the running path visible in the editor
- [ ] Virtual shadow map page pool for the directional light, with the dependency rule for page reuse (`research/graphics/shadows-and-voxel-lighting.md`)
- [ ] Voxel cone tracing or slim-voxel LRSM measured against our baked and screen-space options on the GTX 1050

## Animation and C# research tracks (from `research/animation/` and `research/dotnet/`)

- [ ] Parent-first joint layout with a rule test; forward kinematics tested against hand-computed poses (`research/animation/kinematics-and-ik.md`)
- [ ] Two-bone analytic IK with pole vectors, and FABRIK for longer chains, each with tests against an analytic answer
- [ ] Linear blend skinning with four weights per vertex; a rest-pose test that renders the bind pose
- [ ] Clip format with smallest-three quaternions and segmenting, measured with the mesh-based error metric (`research/animation/compression-and-data.md`)
- [ ] Damped springs for secondary motion with a fixed step and a frame-rate independence test
- [ ] Animation budget per frame by significance, with overruns reported in the Output dock (`research/animation/crowds-and-lod.md`)
- [ ] Four crowd representations (skeletal, reduced, VAT, impostor) with dithered or crossfaded transitions; benchmarks at 100, 1,000 and 10,000 agents
- [ ] C# hosting through the supported `hostfxr` path, framework-dependent, with the empty-call baseline measured (`research/dotnet/hosting.md`)
- [ ] Generation-checked handles for every engine object crossing into C# (`research/dotnet/runtime-design.md`)
- [ ] Migration tests: a Unity script, a Godot script, and an Unreal-style script, each ported and run to the same expected state (`research/dotnet/engine-compatibility.md`)
- [ ] Native AOT build of the C# test set, with its reflection-trim report (`research/dotnet/plan.md`)

## Lighting, shadows, and compilation research tracks (from `research/graphics/` and `research/dotnet/`)

- [ ] Moment shadow maps against the current four-tap PCF on the same scene: quality at the same memory, GPU time per pass (`research/graphics/lighting-and-shadows.md`, section 4)
- [ ] PCSS as the soft-shadow reference for spot and directional lights
- [ ] Normal-offset and slope-scaled bias, tested on a flat plane at grazing angles
- [ ] LTC area lights with the authors' tables; an area-light energy test against analytic irradiance
- [ ] Screen-space contact shadows with a step budget and a test that the march stays inside the depth buffer
- [ ] Split-sum IBL, SH irradiance, and a Hillaire-style sky as the environment path
- [ ] Stochastic light culling for area-light-heavy scenes, after LTC
- [ ] Shadow comparison images at fixed camera angles for banding and light leaking, per option
- [ ] C# shipping path decided by a NativeAOT evaluation; no C or Rust output planned (`research/dotnet/compiling-csharp.md`)
- [ ] Work through `research/remaining.md`, in its order, before the features that depend on each area

## Assets, particles, and transparency research tracks (from `research/assets/`, `research/effects/`, `research/graphics/transparency.md`)

- [ ] glTF import in three stages (import, cook, load), with the Khronos sample models as golden tests
- [ ] Core accessors, strides, and sparse accessors first; then quantisation, meshopt, KTX2 via `KHR_texture_basisu`, and GPU instancing
- [ ] Content hashing for assets, from the first cook stage; dependency graph in the cooked output
- [ ] GPU particle system with emit, update-and-compact, and indirect draw passes; seeded and reproducible on one machine
- [ ] Soft particles and additive blending in the first particle version
- [ ] Off-screen particle rendering with a measured saving before it becomes the default (nearest-depth upsampling if used)
- [ ] Transparency test scene (intersecting panes, smoke, foliage, glass) rendered by each technique at fixed camera angles
- [ ] WBOIT for smoke and haze, weight tuned on the test scene, compared with depth peeling
- [ ] Alpha to coverage for foliage once MSAA is confirmed in the renderer
- [ ] Refraction pass for water and glass after the opaque colour copy exists
