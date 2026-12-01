# Research status and what to do next

## Where the research stands

- **57 documents**, about 50,000 words, across graphics, core mechanics, scripting, C#, animation, assets and effects, runtime systems, engineering, platforms, networking, accessibility, and the editor.
- **280 numbered sources.** Roughly 144 are checked against a source or by search, about 120 are from memory, and about 16 are secondary or community. The split is approximate: an entry with both labels counts as checked. The status of each is in `sources.md`.
- **Every item on the original remaining list** has a document. Several documents still name open questions inside them.

Literature research has reached diminishing returns for the current plan. Further papers mostly repeat known techniques. The questions that block progress now are answered by measurement on the reference machine (a GTX 1050 laptop and a one-vCPU, 2.3 GHz development VM), not by reading.

## The open questions that need measurements

Each item lists the question, the measurement that answers it, and the document it belongs to.

1. **Indirect light on the GTX 1050: probes or a surface cache?** Build a probe grid and a simple surface cache on one scene, measure time per frame and memory, and compare quality against a path-traced reference. (`graphics/lighting-and-shadows.md`, `engines.md`)
2. **Moment shadow maps against four-tap PCF.** Same scene, same memory budget, GPU time per pass, and banding and leaking at fixed camera angles. (`graphics/lighting-and-shadows.md`, section 4)
3. **Shadow acne with normal-offset and slope-scaled bias.** A flat plane at 10, 45 and grazing angles, per bias option. (`graphics/lighting-and-shadows.md`, section 3)
4. **Cluster LOD versus our discrete LOD on dense meshes.** Triangle count and frame time on the same mesh set, with compute culling and indirect draws, since mesh shaders are not on Pascal. (`research/recent.md`, `rendering.md` section 2)
5. **Far-distance grass.** Authored-texture replacement against impostors generated from our own renders. (`rendering.md` section 8, `games.md`)
6. **TAA variance clipping and ghosting.** A moving thin-wire grid and foliage, compared with 8x supersampling. (`graphics/temporal-and-post.md`)
7. **Transparency technique for smoke and haze.** Weighted blended OIT against depth peeling on the same test scene. (`graphics/transparency.md`)
8. **Particle off-screen rendering.** 10,000 additive sparks at 1080p, with and without off-screen rendering. (`effects/particles.md`)
9. **Script runtime for layer 2.** Lua 5.4 against WebAssembly on the three test scripts (movement, event-heavy, hostile), on the reference CPU. (`scripting/plan.md`)
10. **C# call overhead across the boundary.** The empty-call baseline and the GC pause distribution under the scripts benchmark. (`dotnet/runtime-design.md`)
11. **Input latency end to end.** A light sensor and a high-speed camera on the reference machine, from press to photon. (`runtime/input-ui-audio.md`)
12. **Glyph rendering for UI text.** SDF glyphs at the sizes the menus use, compared with bitmap glyphs for sharpness. (`runtime/input-ui-audio.md`)

Each measurement is recorded in `benchmarks.md` with its command, hardware, and result. A question closes when its decision is recorded in `decisions.md`.

## Research gaps still worth a document

These are real, but lower priority than the measurements above. Each would take one focused session.

- **Physics contact cache and warm-start data layout**, the one piece of the solver the physics document names without describing.
- **Streaming of the scene and of clips**, including the I/O scheduler and the budgets of the streaming system.
- **Editor interaction design**: selection, gizmo maths, and snapping, in Godot's 3D editor plugin (the file has to be located at import; `editor.md` notes it).
- **Dewitters game loop**: the article is cited from memory and has not been located. Confirm or replace it with Fiedler's material, which is checked.
- **Arena allocator article** (Fleury): cited from memory and not located. The arena pattern itself is standard.
- **Mobile GPU specifics**: the vendor architecture guides named in `platforms.md` have not been read.

## Order of work from here

1. **Build the measurement harness first.** *(Done: `crates/weave-bench` with the recording log, and the pinned profiling scene. Still to do: Tracy zones.)* A profiling scene with a recorded command, Tracy zones for the heart tick and the render passes, and a benchmark writer that records to `benchmarks.md`. Every later measurement depends on it.
2. **Answer questions 2, 3 and 6** (shadow filtering, bias, TAA). They sit on code that already exists in the renderer, so they cost least.
3. **Answer question 1** (indirect light) with a probe grid, because it sets the GI design for the next two phases.
4. **Answer questions 9 and 10** (script runtime and the C# boundary) before any second scripting layer is built.
5. **Answer questions 4, 5 and 8** (dense meshes, grass, particles) when their phases start.
6. **Answer question 11 and 12** (input latency and UI text) when the input and UI layers are built.

## What research should not do next

- Add more techniques to a document without a measurement or a decision that needs it. The documents are already longer than they can be kept accurate.
- Rewrite the older documents in new words. Their claims are checked against the sources list; changing wording without a check adds risk, not knowledge.
- Expand the bibliography with items that do not change a plan. Each new entry should name the decision it supports.
