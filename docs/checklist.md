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
- [x] A benchmark runner that writes a results file (today results are copied by hand)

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

- [x] Fixed timestep: `FixedClock` with an accumulator, a frame clamp and a step cap; `Runtime::advance` runs the owed steps and reports the render alpha (`docs/heart.md`, 17 tests)
- [ ] Determinism rules 1 to 4 in `loop-and-time.md`: the clock and the tick count are in place; rule 2 (seeded randomness owned by the world) and rule 4 (fixed operation order across threads) are still to do
- [x] Per-tick state hash in the heart (structure, transforms, scripts, groups, lifecycle flags; component values still to add; `docs/heart.md`)
- [x] Frame-time clamp (spiral-of-death protection); the counter in the Output dock is still to do
- [x] Churn benchmark: add and remove components per tick, before scripts make churn common (`data-and-memory.md`)
- [x] Rule: no allocation in the tick except from a world-owned arena or pool (check current code first)
- [ ] Physics crate with sequential impulses, warm starting, and contact IDs (`physics.md`)
- [x] Fixed-seed network simulator for future netcode tests (`networking.md`)
- [ ] Skeleton and linear blend skinning, then inertialization for transitions (`animation.md`, phase 1)
- [ ] Schema migrations before the first public scene format (`scripting-and-tooling.md`)
- [ ] Asset import step with content hashes, before materials (`scripting-and-tooling.md`)
- [ ] Lock-free command queue to an audio thread, with simulation events tagged by tick (`audio.md`)

## Scripting and shadow research tracks (from `research/scripting/` and `research/graphics/`)

- [ ] Benchmark three scripts (movement, event-heavy, hostile) on Lua 5.4 and WebAssembly; record the decision (`research/scripting/plan.md`)
- [ ] Native Rust script reload at the frame boundary, with rollback on failure, tested by 1,000 reloads against a state hash
- [ ] Instruction budget and memory limit per script per tick, with overruns reported in the Output dock
- [ ] Command-buffer writes for untrusted scripts; capability lists for mods, deny by default, logged
- [x] Stable-ID handles: handles carry the entity generation and refuse stale use (`tests/handles.rs`)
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

## Remaining research tracks (from `research/world/`, `research/runtime/`, `research/engineering/`, `research/platforms/`, `research/networking/`, `research/accessibility/`)

- [ ] Geometry clipmap terrain with morphing and skirts; a crack test along ring boundaries with a fixed camera path
- [ ] Gerstner water first (analytic, deterministic for buoyancy); Fresnel and refraction from the transparency pass
- [ ] TAA with variance clipping and Halton jitter; a test scene compared with 8x supersampling
- [ ] Temporal upsampling replacing the spatial upscale in dynamic resolution, FSR-class target on the GTX 1050
- [ ] Filmic tone mapping (Hable) with auto-exposure from a luminance histogram; pyramidal bloom
- [ ] Input device backends behind a normaliser, action map on top, input log per tick
- [ ] Input latency measured end to end on the reference machine with a light sensor
- [ ] Retained UI for menus with a focus tree doubling as the accessibility tree; SDF text; immediate HUD
- [ ] cpal output with a mixing graph and buses; tick-tagged audio events
- [ ] Atomic saves with a backup; the scene format as the save format; a migration test per shipped version
- [ ] String keys with a message format; RTL and CJK layout tests before a second language
- [ ] Tracy zones and RenderDoc captures on a fixed profiling scene with its recorded command
- [ ] Property tests for editor undo; fuzzing for the file readers; golden and image tests for every planned comparison
- [ ] CI on Linux and Windows with a self-hosted GPU runner; reproducible, locked builds
- [ ] WGSL shaders shared across desktop and WebGPU through wgpu; TBDR-aware render passes for mobile
- [ ] GameNetworkingSockets evaluated through its C interface behind a Rust wrapper; licence and build checked
- [ ] Contrast and colour checks as tests; remapping test in CI; subtitles keyed to audio events
- [ ] Input buffering and coyote time as tick-counted rules, each with a test
- [ ] Dynamic AABB tree for moving objects with a tuned fat margin
- [ ] Retargeting with bone-role mapping and foot-contact preservation; automatic mapping still open

## Next steps from the research (from `research/next.md`)

- [x] Measurement harness: `crates/weave-bench` (min, median, max, warm-up, host information, append-only log that refuses duplicate IDs; 7 tests). The heart benchmark records itself through `WEAVE_BENCH_LOG` (entry C-004).
- [x] Fixed profiling scene: `weave_bench::fixture::profiling_scene`, seeded, with a pinned fingerprint and a save-and-load test (`docs/benchmarks.md`)
- [ ] Tracy zones for the heart tick and render passes (not started; needs a dependency decision)
- [ ] Shadow filtering (moment shadow maps against PCF), bias (normal offset and slope scale), and TAA variance clipping, each with a recorded comparison
- [ ] Indirect light on the GTX 1050: probe grid against a simple surface cache, with time, memory and quality
- [ ] Script runtime for layer 2 (Lua 5.4 against WebAssembly) and the C# empty-call baseline, before a second scripting layer is built
- [ ] Dense meshes (cluster LOD against discrete LOD), grass (authored texture against impostors), and particles (off-screen against on-screen), when their phases start
- [ ] Input latency end to end and UI text (SDF against bitmap) when the input and UI layers are built

## Components (from `research/components/`)

- [ ] Decisions: definition, instance, and override terms; the rule that a definition is never changed by an instance; local IDs as the override key
- [ ] Local IDs in the file format with a version bump, a migration of the sample files, and reserved `ComponentDef` and `Groups` (phase 1)
- [ ] Definitions saved from a subtree; instances with field overrides, additions and removals; per-instance script state (phase 2)
- [ ] Groups: persistent and runtime memberships, deterministic queries, deferred group calls, editor chips and filter, scale test (phase 3)
- [ ] Base component as the default new object, with mesh, material, audio and script slots, and the "no mesh" report (phase 4)
- [ ] Godot-derived UI controls in the order given: Control base, containers, display, input, scrolling, overlays, tabs, text (phase 5)
- [ ] Nested definitions, variants, apply and revert with the affected-instance check, and the cycle and orphan tests (phase 6)

## Heart work (this round)

- [x] Object groups in the heart: join, leave, query, despawn cleanup, persistence flag, validation (`docs/heart.md`)
- [ ] Groups: deferred group calls at the tick boundary; group membership in the scene file (depends on phase 1 of `research/components/plan.md`)
- [x] Component values in the state hash, through `register_component_hash` and the value tags (`docs/heart.md`)
- [x] Churn benchmark: about 74 ns per insert or remove on unloaded objects (C-005)
- [x] Seeded randomness owned by the world, in the state hash (determinism rule 2)
- [x] Stale-handle refusal after slot reuse, tested (the generation check the scripting plan asks for)

## File formats (this round)

- [x] Format version 1 (single version until release): group section, checks on load, documented layout (`docs/scene-format.md`)
- [x] Specification written out byte by byte, with a conformance test on a real saved scene (chunk CRCs, offsets, schema hash)
- [x] Group records checked on load: names, duplicates, members present in the file; failures change nothing (tests)
- [x] Corruption in any section reported by section name and chunk (tests)
- [ ] Overrides stored in files, keyed by object ID, with additions and removals: depends on the instance model (`research/components/` phase 2); the next format change after it
- [ ] Schema migrations: not needed before release (the format refuses a changed schema and names it); required after release
- [ ] Compression: decided after measuring real scenes, before release

## Loom finishing pass (this round)

- [x] `weave-loom` split into format, registry, values, encode, decode, apply, codec, and the public API in `lib.rs` (no behaviour change; 37 loom tests)
- [x] Truncation at every length refused, with the target world unchanged (test)
- [x] Seeded random damage to scene and object files: no panics, refused loads change nothing (tests)
- [x] Public types re-exported from the new modules; clippy clean across the workspace
- [ ] Overrides in files (after the instance model, components plan phase 2)
- [ ] Schema migrations (after the first release)
- [ ] Compression (decide from measurements on real scenes, before release)
- [ ] Encryption (plan 11.2, not started)

## Cleanup pass (this round)

- [x] Heart no longer depends on `weave-macros`, not even as a dev-dependency; derive-based tests moved to `crates/weave-heart-tests` (147 tests across the two crates)
- [x] Unified bencher: `cargo run --release -p bench` runs every CPU benchmark on the reference scene and records one `R-` entry (R-002 is the first run with the scripted scene; R-001 measured nothing useful)
- [x] Reference scene runs its scripts: objects are loaded and a `Spinner` script is attached; fingerprint re-pinned
- [x] `renderer.rs` split into `renderer/` modules (mod, draw, batch, instances, layouts, upscale); shader paths corrected; 73 renderer tests pass
- [x] Heart library code has no `unwrap` or `expect`; invariant lookups return graceful results
- [x] Loom, editor, renderer, and bench library code: reader, format checks, name searches, id lookups, mesh and texture code, and the render graph return errors instead of panicking
- [ ] Remaining library `unwrap`/`expect`: the bench fixture's tests and runner keep theirs by design (test and binary code); recount with the same method before each release
- [x] Renderer split further: `draw.rs` into setup, settings, report, uploads, and the frame itself; the root module into resources, pipelines, culling, targets, and a test file. The largest renderer module is now `resources.rs` at 774 lines (GPU buffers and bind groups); the next split is its buffer creation from its bind-group logic. 73 renderer tests and the full workspace (302) pass; clippy is clean.

## Started from the checklist (this round)

- [x] Fixed-seed network simulator: `crates/weave-netsim` (latency, jitter, loss, duplication, reordering; the same seed gives the same delivery trace; 8 tests)
- [x] Allocation measurement: the bencher counts allocations per tick on the scripted scene. Steady state is 0.00 per tick (R-004). The first tick, which loads objects, is not in the measurement.
- [ ] Enforce the no-allocation rule with a test so a regression fails, not only shows in the bencher
- [ ] Determinism rule 4 (fixed operation order across threads), when parallel systems exist

## GPU benchmarks in the unified bencher (this round)

- [x] The unified bencher runs the GPU section when an adapter is present: an offscreen renderer draws 10,000 cubes, and the entry records the adapter name, backend, type, frame times, and per-pass GPU times where timestamp queries are supported
- [x] Software adapters are labelled as CPU emulation, not GPU results; unsupported timestamp queries are reported as not measured, not zero (R-007; R-005 and R-006 recorded zeros and are superseded)
- [ ] The reference GPU (GTX 1050) run: the bencher on that machine, with its adapter recorded, is the first real GPU result
- [ ] `showcase` and `render-bench` window modes stay separate; they need a display, not an adapter

## Window benchmarks folded into the bencher (this round)

- [x] render-bench's dense mode runs in the bencher as four offscreen scenarios: culling on and off, occlusion on and off, and 1 versus 16 lights (10,000 instances each)
- [x] showcase is approximated in the bencher by a showcase-style scenario: shadows, ambient occlusion, normal maps, reflections, four lights, 485 instances, offscreen. It is not the windowed demo.
- [x] Each scenario records instance and light counts, which features were on, frame times, and per-pass GPU times where supported (R-009). R-008 recorded an error for every dense scenario, because the renderer needs at least one normal map; it is superseded.
- [ ] render-bench's shader reload scenario is not ported. It tests that a broken shader keeps the last good frame drawing, which is a correctness check, not a timing. It needs its own test in weave-eye.
- [ ] The windowed showcase and render-bench still exist as separate programs, for looking at the renderer on screen. They are not benchmarks any more.

## Lighting look (this round)

- [x] Frame readback from the offscreen renderer (`read_output_rgba`), so frames can be inspected and measured
- [x] Look-development program: `cargo run --release -p lookdev -- showcase|dense` writes a PNG and prints brightness, clipping, and dark-pixel shares
- [x] Showcase surfaces and lights balanced (warm cubes, darker ground, weaker bump strength, lower light intensities)
- [x] Distance haze option (`set_fog`), off by default, documented in `docs/lighting.md`
- [ ] Ambient occlusion is on in the showcase but barely visible at contacts; measure its contribution before tuning
- [ ] Shadows are four-tap PCF; soft or filtered shadows (moment maps, PCSS) are the next visible improvement
- [x] Post-processing stage: intermediate colour target, a post pass into a second target, bloom (16-tap, threshold 0.8) and vignette, off by default (`docs/lighting.md`)
- [x] Highlights scene (`lookdev highlights`) shows bloom on bright cubes
- [x] Post options: bloom threshold, radius, saturation, contrast, vignette, set in one call (`set_post_options`)
- [ ] Sky gradient (the sky is a flat colour)
- [ ] Check the reference GPU's look against the lavapipe image

## Post-processing (this round)

- [x] The intermediate scene target is always present; the upscaler reads the post output. At full scale the upscaler's sharpen step now runs too, which changes the output slightly.
- [ ] Post pass timing in the bencher and in the timing report, separate from the graph slot
- [ ] Tone curve choice exposed as a setting (ACES is fixed in the surface shader)

## Post options and the highlights scene (this round)

- [x] Post shader fragment rewritten: each value read from its packed slot, grade applied once (the earlier version declared values twice)
- [ ] True HDR path: wider scene target and tone mapping in the post pass, so highlights are not clipped before bloom and a tone curve can be chosen
- [ ] Post pass timing in the bencher
