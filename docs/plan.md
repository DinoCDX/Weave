# WeaveEngineX plan (rev 7)

This replaces rev 6. Rev 6 assumed a from-scratch editor, a CLI, and a text scene format. Those assumptions are no longer true. Everything still in force is listed here. The checklist is in `checklist.md`, research in `research/`.

## Principles

1. **Explicit over magic.** Components, scripts, and file formats are explicit types with stable names and hashes.
2. **Measure before claiming.** Every performance claim needs a reproducible command and a result on named hardware. Software-driver numbers are not performance claims.
3. **Borrow, do not reinvent, the proven parts.** Godot's editor is the base for the editor. Published techniques (see `research/`) are the base for rendering.
4. **Stay small in each step.** Each phase ends with working tests and clippy, and a demo that can be run.

## What exists

- **weave-heart:** object world (stable IDs, names, parent/child, transforms), components through a derive macro, scripts (named and modular), lifecycle, services, platform overrides, revision counter for editor change tracking.
- **weave-eye:** wgpu renderer. Forward shading with clustered lights, directional shadows (one cascade, PCF), screen-space AO with depth-aware blur, per-vertex baked AO (BVH, 64 closest-hit rays), hemisphere ambient, metal environment reflection, triplanar normal maps with per-object texture-array layers, GPU culling, Hi-Z occlusion, discrete LOD, shadow cache, dynamic resolution, and an offscreen mode for editor viewports.
- **weave-loom:** binary scene (`.wsc`) and object (`.wobj`) formats with checksums, string tables, schema hashes, validate-then-apply loading, overrides on instances, and scripts by name.
- **weaver-editor:** editor document model with undoable edits, hierarchy queries, fuzzy matching, and autocomplete and tokenising logic. No UI.
- **examples:** triangle, cube, render-bench, heart-bench, showcase.

## Direction: the editor

The editor is Godot's C++ editor, copied and edited, not rebuilt. Full plan in `editor.md`. In short: take Godot's source (MIT), keep its layout, theme, docks, and workflows, remove what we do not need (2D, AssetLib, export, Android and web templates, its GDScript runtime), and port only the modules where our needs differ, starting with the object and scene model, the inspector, and the script editor's completion logic. Each ported file keeps the Godot copyright notice and records its origin.

## Direction: rendering and content

Priority order, reasoned in `research/rendering.md`:

1. Materials: PBR metallic-roughness, glTF import, material assets, material editing in the inspector.
2. Lighting quality: cascaded shadows, point and spot shadows, image-based lighting, GTAO.
3. Scale: GPU-driven culling and cluster lists, meshlets or LOD clusters for dense geometry.
4. Vegetation: instanced grass with wind and distance LOD, based on the techniques in `research/engines.md`.
5. Global illumination: probes first, then screen-space or voxel GI, evaluated against cost on the GTX 1050 target.

Features from larger engines are imported one at a time, each with a benchmark and a written decision. Nothing is ported as a whole system.

## Targets

- **Reference GPU:** NVIDIA GeForce GTX 1050 (laptop, 60 Hz display). Current result: 60 fps on the showcase scene (B-001).
- **Platforms:** Linux is the development platform. Windows is type-checked but not yet run. Android is not started.
- **Toolchain:** Rust 1.100.0, pinned in `rust-toolchain.toml`.

## Non-goals (for now)

- Non-Rust script authoring. Scripts are Rust types, registered at compile time.
- A command-line tool. Everything goes through the editor.
- Networking, audio, and physics. These are later phases, and nothing in the current docs depends on them.
