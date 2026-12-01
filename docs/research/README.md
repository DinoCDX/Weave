# Research

Four documents, and the bibliography:

- `engines.md`: what Godot, Unity, Unreal, RAGE, and Ghost of Tsushima do, what is public, and what we take.
- `rendering.md`: the rendering techniques we will implement, in priority order, with sources and sketches.
- `materials.md`: material models, the glTF 2.0 parameter set we import, and the material pipeline.
- `gpu-gems.md`: the GPU Gems chapters that bear on the engine, with what each contributes.
- `recent.md`: systems from 2021 to 2026 (Gaussian splatting, neural materials, work graphs, denoising, upscaling).
- `games.md`: innovative games (Noita, Teardown, Factorio, and others), with what to take from each and how strong the source is.
- `core/`: the core mechanics of engines: the loop and time, data and memory, physics, animation, networking, scripting and tooling, and audio (see `core/README.md`).
- `graphics/shadows-and-voxel-lighting.md`: virtual shadow maps, voxel cone tracing, slim voxels, and the Ptero question (no engine by that name was found).
- `scripting/`: the scripting systems in depth (see `scripting/README.md`).
- `animation/`: animation research: IK (CCD, FABRIK, two-bone, Jacobian, full-body), procedural and physics-based animation, skinning and facial, compression (ACL), crowds and LOD (Unreal Mass and the Animation Budget Allocator), and state and blending (see `animation/README.md`).
- `dotnet/`: C# and .NET scripting: hosting .NET from a native engine, the Unity, Godot and Unreal C# surfaces, runtime design, and the plan (see `dotnet/README.md`).
- `graphics/lighting-and-shadows.md`: the full lighting and shadow survey (area lights with LTC, filtered shadows from PCF to moment maps, cascades and pages, contact and ray-traced shadows, many lights, environment and sky).
- `dotnet/compiling-csharp.md`: whether C# can compile to C or Rust (IL2CPP, NativeAOT, existing translators, and what a backend would take).
- `remaining.md`: the research that is still missing, in priority order.
- `assets/gltf-and-import.md`: the glTF 2.0 data model, the extensions we need, the import, cook, and load pipeline, content hashing, and validation.
- `effects/particles.md`: GPU particle systems, off-screen rendering with depth-aware upsampling, soft particles, and costs.
- `graphics/transparency.md`: every transparency technique (sorting, depth peeling, linked lists, WBOIT, coverage, stochastic, additive, refraction) with a decision guide.
- `world/terrain-and-water.md`: terrain (clipmaps, quadtrees, tessellation, virtual textures, procedural generation) and water (Gerstner, FFT ocean, shading, shorelines).
- `runtime/input-ui-audio.md`: input (device backends, action maps, latency), the UI (immediate or retained, SDF text, accessibility tree), and audio (backends, mixing graph).
- `runtime/saves-and-localisation.md`: atomic saves, corruption recovery, versioning, and localisation (string keys, plurals, RTL, CJK, fonts).
- `engineering/profiling-testing-build.md`: profiling tools and rules, the testing strategy (property, fuzz, golden, image, determinism, replay), and CI and packaging.
- `platforms/platforms.md`: Windows, Linux, Android (tile-based GPUs), WebGPU, consoles (under NDA), and a requirements matrix.
- `networking/transport.md`: transport protocols, NAT traversal, reliability, and the GameNetworkingSockets plan.
- `accessibility/accessibility-and-game-feel.md`: the accessibility guidelines mapped to the engine, input buffering and coyote time, and feel.
- `core/second-pass.md` (this round's `remaining-second-pass.md`): broad phase in practice, retargeting, and editor undo.
- `graphics/temporal-and-post.md`: TAA, temporal upsampling, tone mapping, bloom, depth of field, and grading.
- `next.md`: where the research stands, the measurements that answer the open questions, and the order of work.
- `sources.md`: every citation, with its status (checked, memory, community, or secondary).

## Open research questions

Each question names the measurement or source that would settle it.

1. **Probes or a surface cache for indirect light, on the GTX 1050.** Lumen's cache is the reference. A probe grid is cheaper to build and easier to make work on weak hardware. Settle with: a benchmark of both on the same scene, with time per frame and memory.
2. **Far-distance grass.** Whether the authored-texture replacement reported for Ghost of Tsushima works for us, or whether impostors generated from our own renders are better. Settle with: the talk (Wohllaib, GDC 2021) for the technique, then a test scene.
3. **Blade stretching in view space.** How far the stretching holds up at the edges of the view and at grazing angles. Settle with: an image test at a fixed set of camera angles.
4. **Cluster LOD versus discrete LOD.** Whether cluster LOD (Nanite's idea) gains enough over our discrete LOD on dense meshes to justify its data format. Settle with: triangle counts and frame time on the same mesh set, with each approach.
5. **Shader branching versus permutations for materials.** Whether the material branches cost measurable time on the GTX 1050. Settle with: a benchmark of one shader with branches and the same shader specialised.
6. **Light probe storage format.** Spherical harmonics order (2 or 3) against the quality of diffuse bounce. Settle with: a reference render compared against a path-traced image.
7. **Wind model.** Whether a noise-based wind field gives the look we want, or whether a simulated field (as in the Rockenbeck talk) is needed. Settle with: the talk for the simulated approach, then a comparison render.
8. **Physically based energy.** Whether our GGX and Smith terms conserve energy under the white furnace test as specified in `materials.md`. Settle with: the test, once the material code exists.
