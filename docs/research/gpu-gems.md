# GPU Gems: chapter index

The three GPU Gems volumes (NVIDIA, Addison-Wesley, 2004, 2005, 2007) are the densest public source of practical real-time techniques. This index lists the chapters that bear on WeaveEngineX, what each contributes, and what we would take. Titles and authors were checked against NVIDIA's online copies and table-of-contents pages unless marked *memory*.

Each entry: **what it solves**, **what we take**, and **status** in our engine.

## GPU Gems (2004)

- **Ch. 7, Rendering Countless Blades of Waving Grass** (Kurt Pelzer). Grass as a texture of many blades drawn as a few polygons, with three animation strategies (CPU per cluster, GPU per vertex, GPU per object). *Take:* the baseline for our instanced grass; the three strategies are a ready-made test matrix. *Status:* not started.
- **Ch. 17, Ambient Occlusion** (Matt Pharr, Simon Green). Ambient occlusion as accessibility plus average unoccluded direction, computed by sampling the hemisphere (rejection sampling of directions is in the chapter). *Take:* the definition our baked AO uses (`weave-eye` bake, 64 closest-hit rays). *Status:* implemented as per-vertex bake.

## GPU Gems 2 (2005)

- **Ch. 1, Toward Photorealism in Virtual Botany** (David Whatley). A full vegetation system: scene management, a grass layer, a ground-clutter layer, tree and shrub layers, shadowing and post-processing. *Take:* the layered structure of vegetation (grass, clutter, shrubs, trees), each with its own density and LOD. This is the closest published blueprint for a whole foliage system. *Status:* not started; sets the vegetation phase's structure.
- **Ch. 2, Terrain Rendering Using GPU-Based Geometry Clipmaps** (Asirvatham, Hoppe). Terrain as nested rings of fixed-size grids that move with the camera, with heights fetched in the vertex shader. *Take:* terrain LOD with bounded vertex count and no CPU mesh rebuild. *Status:* not started.
- **Ch. 6, Hardware Occlusion Queries Made Useful** (Wimmer, Bittner). When occlusion queries pay off, and how to use their latency without stalling. *Take:* the rule for when occlusion culling is worth its cost. We have Hi-Z instead; this chapter is the measurement guide for choosing. *Status:* Hi-Z implemented; the chapter's decision rule is not yet applied.
- **Ch. 7, Adaptive Tessellation of Subdivision Surfaces with Displacement Mapping** (Bunnell). *Take:* displacement as a LOD-driven detail source. *Status:* not started; low priority until dense geometry matters.
- **Ch. 12, Tile-Based Texture Mapping** (Li-Yi Wei). Larger virtual textures synthesised at runtime from a small set of tiles in a pixel shader. *Take:* a cheap way to avoid large texture memory for terrain and surfaces. *Status:* not started.
- **Ch. 14, Dynamic Ambient Occlusion and Indirect Lighting** (Bunnell). Surface elements (disks) with occlusion and indirect light computed per frame, so AO and bounce work on animated geometry. *Take:* the dynamic AO that GTAO (`research/rendering.md`) would replace. Bunnell's surface-element approach is the one to compare against. *Status:* our SSAO is screen-space; this is the object-space alternative.
- **Ch. 16, Accurate Atmospheric Scattering** (O'Neil). Sky scattering in real time. *Take:* the sky model for outdoor scenes. *Status:* not started (checked as a chapter title only).
- **Ch. 17, Efficient Soft-Edged Shadows Using Pixel Shader Branching** (Yury Uralsky). Soft shadows from one shadow map by blurring the shadow test, with branching to skip work where the penumbra is hard. *Take:* the cheap soft-shadow path for distant or low-priority lights, before PCSS. *Status:* not started.
- **Ch. 18, Using Vertex Texture Displacement for Realistic Water Rendering** (in the CD index). *Take:* water surfaces driven by a displacement texture. *Status:* not started.
- **Ch. 19, Generic Refraction Simulation** (in the CD index). *Take:* screen-space refraction for water and glass. *Status:* not started.
- **Ch. 24, Using Lookup Tables to Accelerate Color Transformations** (Jeremy Selan). Colour grading as a 3D lookup table. *Take:* the colour-grading path for post-processing. *Status:* not started.
- **Ch. 35, GPU Program Optimization** (Cliff Woolley). Data-parallel patterns and their cost. *Take:* a checklist for shader and compute review. *Status:* reading list.

## GPU Gems 3 (2007)

- **Part I, Geometry.** Ch. 2, *Animated Crowd Rendering* (instancing with per-instance animation data). Ch. 3, *DirectX 10 Blend Shapes: Breaking the Limits* (Tristan Lorach). Ch. 4, *Next-Generation SpeedTree Rendering*. Ch. 7, *Point-Based Visualization of Metaballs on a GPU*. The Part I opening chapter on procedural terrain from layered 3D noise is described in the book's review (*memory*, title unverified). *Take:* crowd instancing for many animated objects; blend shapes for facial and deformation work; SpeedTree-style tree rendering as the reference for tree LOD. *Status:* instancing is in place; the rest are not started.
- **Part II, Light and Shadows.** Ch. 8, *Summed-Area Variance Shadow Maps* (Andrew Lauritzen, Waterloo). Variance shadow maps as prefilterable depth moments, with summed-area tables for arbitrary filter sizes. *Take:* a shadow filtering option when PCF is too costly at large penumbra sizes. Light bleeding is the known problem; the chapter gives the mitigation. *Status:* not started.
- **Part II, Ch. 10, Parallel-Split Shadow Maps on Programmable GPUs** (Fan Zhang, Hanqiu Sun, Oskari Nyman). The view frustum split into layers with a separate shadow map for each, with split positions chosen by the practical split scheme. *Take:* the cascade layout for the cascaded shadow maps in `plan.md` (priority 2). The split formula is in `research/rendering.md`. *Status:* one cascade today; this is the next step.
- **Part II, other chapters in the same part** (named in the book's review): improved shadow volumes, high-quality ambient occlusion (an improvement of the GPU Gems 2 chapter 14 method), volumetric light scattering, and GPU-based relighting for offline previews. *Take:* volumetric light scattering for atmosphere once the sky model exists. *Status:* not started.
- **Part III, Ch. 22, Baking Normal Maps on the GPU.** Normal maps baked from high-detail meshes using the GPU. *Take:* the import path for normal maps in the material pipeline (`materials.md`). *Status:* not started; normal maps are currently supplied already baked.
- **Final part, GPU computing.** Chapters on general computing problems (sparse matrix multiplication among them). *Take:* the compute patterns for our light-list building and culling.

## How to use this index

Each chapter enters the plan through a checklist item (`docs/checklist.md`). A chapter is not implemented as written: its method is checked against the current engine, benchmarked on the GTX 1050, and recorded as a decision with its source. The three volumes are about 2,500 pages between them; the entries above are the subset that touches a planned feature.
