# Research

Four documents, and the bibliography:

- `engines.md`: what Godot, Unity, Unreal, RAGE, and Ghost of Tsushima do, what is public, and what we take.
- `rendering.md`: the rendering techniques we will implement, in priority order, with sources and sketches.
- `materials.md`: material models, the glTF 2.0 parameter set we import, and the material pipeline.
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
