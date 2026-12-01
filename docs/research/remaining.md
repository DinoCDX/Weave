# What research is still missing

Every item in this list is now covered by a document, as marked. The list is kept as a record; open questions that remain are noted in each document and in `checklist.md`.

This is an honest list of the areas the research does not cover yet, ordered by how much they would change the engine's design. Each item says what is covered now, what is missing, and what would close the gap.

## Not yet researched in depth

1. **[done: `assets/gltf-and-import.md`] Asset import and content formats.** glTF 2.0 is referenced (`materials.md`) but not analysed: accessors, buffer views, sparse accessors, extensions, and how importers handle texture formats (KTX2, Basis Universal, BC compression). Gap: a format survey and an import-cache design.
2. **[done] Terrain and world generation.** Terrain rendering (geometry clipmaps, GPU Gems 2 ch. 2, referenced) is not analysed. Gap: heightfield LOD, streaming tiles, procedural generation (Wave Function Collapse, Gumin 2016, *memory*), and erosion models.
3. **[done] Water.** Surface simulation, FFT ocean (Tessendorf, *Simulating Ocean Water*, SIGGRAPH course 2001, *memory*), shoreline and refraction. Gap: the FFT ocean and its LOD; GPU Gems 2 ch. 18 and 19 are referenced in `gpu-gems.md` but not read.
4. **[done: `effects/particles.md`] Particles and effects.** GPU particle systems, sorting for transparency, soft particles, and the effects graph used by Unity VFX and Unreal Niagara (*memory*). Gap: a survey of GPU particle simulation and transparency sorting.
5. **[done: `graphics/transparency.md`] Transparency.** Order-independent transparency (weighted blended OIT, McGuire and Bavoil, JCGT 2013, *memory*; per-pixel linked lists) and screen-door dithering (Teardown's approach, `games.md`). Gap: a decision for foliage and glass.
6. **[done] Anti-aliasing and temporal techniques.** TAA and temporal upscaling are referenced (`recent.md`) but the jitter pattern, history rejection, and ghosting are not. Gap: a TAA design and its test scene.
7. **[done] Post-processing.** Bloom (Jimenez 2014, referenced), tone mapping (Hable, Uncharted 2, GDC 2010, *memory*; the ACES fit, *memory*), colour grading LUTs (GPU Gems 2 ch. 24, referenced), and depth of field and motion blur (GPU Gems 3 ch. 27 and 28, not read). Gap: a post stack design.
8. **[done] Sound.** The audio research is a plan only (`research/core/audio.md`). Gap: the audio backend APIs per platform, a mixing graph design, and the spatial audio standards in use (HRTF implementations, Ambisonics decoders).
9. **[done] Input.** Not researched at all. Gap: input abstraction (action maps), gamepad backends (XInput, SDL, the platform APIs), rebinding, and input latency measurement.
10. **[done] User interface.** Not researched. Gap: an immediate-mode versus retained-mode decision for the in-game UI (the editor uses Godot's UI, which is retained), text layout and font rendering (signed distance fields, Valve 2007, *memory*), and accessibility.
11. **[done] Save systems and data versioning.** Partially covered by the schema rules (`scripting-and-tooling.md`). Gap: save slots, migration across versions, and corruption recovery.
12. **[done] Localisation.** Not researched. Gap: string tables, pluralisation, right-to-left layout, and font fallback.
13. **[done] Profiling and diagnostics.** Not researched. Gap: CPU and GPU profilers (Tracy, RenderDoc, PIX, Nsight; *memory*), frame capture, and counters for the budgets this research sets.
14. **[done] Testing strategy.** Partially covered (the determinism and state-hash rules, golden images in the lighting plan). Gap: property-based testing for the physics and animation math, fuzzing of the file formats (`cargo-fuzz`, *memory*), and visual regression testing.
15. **[done] Build, packaging, and release.** Not researched. Gap: CI matrices for Linux and Windows, asset cooking in the build, code signing, and the platform store requirements.
16. **[done] Platforms.** Windows DirectX 12 and Work Graphs (`recent.md`) are partly covered; Android (Vulkan on mobile GPUs), consoles, and WebGPU are not. Gap: a mobile GPU survey (tile-based deferred rendering, bandwidth limits) and a platform matrix.
17. **[done] Networking transport.** The netcode families are covered (`networking.md`); the transport layer (UDP reliability, congestion, QUIC, NAT traversal, relay servers) is not. Gap: a transport survey and the NAT traversal methods used by Factorio (*Friday Facts #76* mentions NAT punching, **checked**).
18. **[done] Accessibility and game feel.** Not researched. Gap: colour-blind modes, subtitles, input remapping as a requirement, and the feel of input response (frame-perfect timing, input buffering).

## Partly researched, needs a second pass

- **Physics implementation details**: the solver is covered; the broad-phase implementation (dynamic BVH versus sweep and prune) and the contact cache's data structure are not.
- **Animation retargeting**: the goal is covered (Gleicher 1998, *memory*); the practical pipeline (rig mapping, bone-length scaling, foot-contact preservation) is not.
- **Editor**: the Godot plan is covered (`editor.md`); the undo merge modes and inspector mapping are named, not designed.

## Order to research next

1. Asset import and glTF (blocks the material and animation pipelines).
2. Profiling and diagnostics (blocks every performance decision).
3. Input and UI (blocks any playable game).
4. Transparency and post-processing (visible quality for most scenes).
5. Terrain and water (world scale).
6. Platforms and build (blocks shipping).
7. The rest, as the features reach them.
