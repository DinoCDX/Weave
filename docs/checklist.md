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
