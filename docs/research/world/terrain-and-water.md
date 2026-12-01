# Terrain and water

## Terrain

### Representation

A heightfield: a grid of heights over the xz plane. Simple, compact (one value per sample), and the basis of nearly every open-world terrain. Limits: no overhangs or caves (those need voxels or a separate mesh, covered in `shadows-and-voxel-lighting.md` and `games.md`), and the grid resolution is fixed unless the terrain is tiled.

### Level of detail: geometry clipmaps

**Source.** Asirvatham and Hoppe, *Terrain Rendering Using GPU-Based Geometry Clipmaps*, GPU Gems 2 chapter 2 (**checked**: the NVIDIA chapter list). Nested square rings of fixed-size grids centred on the camera. Each ring has double the spacing of the one inside it. The grids are fixed in size and move with the camera, and heights are fetched from a texture in the vertex shader, so the CPU never rebuilds the mesh. Vertex count stays bounded however far the terrain extends.

**Mechanics (sketch).**

```wgsl
// Clipmap vertex: snap the ring to its own grid and fetch height in the vertex shader (sketch).
let ring_spacing = base_spacing * f32(1u << ring);
let grid_origin = floor(camera_xz / ring_spacing) * ring_spacing;
let world_xz = grid_origin + vertex_grid_xz * ring_spacing;
let h = textureSampleLevel(height_map, s, (world_xz - map_origin) / map_size, 0.0).r;
out.position = view_proj * vec4<f32>(world_xz.x, h * height_scale, world_xz.y, 1.0);
// Morph between rings near the boundary to avoid cracks and popping (morph factor from distance).
```

**Cracks and popping.** Adjacent rings with different spacing leave gaps at their boundary; the standard fix is to skirt the ring edges downward and to morph vertices toward the coarser level near the boundary (*memory*; the GPU Gems chapter describes the morphing).

### Alternatives

- **Quadtree / chunked LOD** (CPU-selected chunks, each a fixed mesh at its LOD; seams fixed by skirts or by matching edges). Simple to reason about, and used widely. The chunk count and CPU selection cost grow with view distance. Source: Ulrich, *Rendering Massive Terrains Using Chunked Level of Detail Control*, SIGGRAPH 2002 course (*memory*).
- **Tessellation-based terrain** (hull and domain shaders or mesh shaders, adaptive subdivision by screen-space edge length). Flexible, needs hardware tessellation; the GTX 1050 supports hardware tessellation (*memory*).
- **Virtual textures** for terrain materials (Mittring and Dudash, SIGGRAPH 2008, `research/engines.md`): the material splat maps and detail textures stream by page.

### Terrain materials and detail

Splat maps blend several material layers by weight; triplanar projection avoids stretching on steep slopes (our normal maps already use triplanar, `D-N1`). Tile-based texture mapping (GPU Gems 2 chapter 12, **checked** in the chapter list) breaks up repetition.

### Procedural generation

Heightfields from layered noise: fractal Brownian motion of Perlin or simplex noise (Perlin, *An Image Synthesizer*, SIGGRAPH 1985; *memory*), with erosion as a post-process. Hydraulic erosion simulates water flow on the heightfield (Musgrave et al. 1989 for early models; Mei, Decaudin, Hu 2007 for an efficient simulation; *memory*). Gumin's Wave Function Collapse (2016, *memory*) generates tiled structures by constraint propagation, useful for towns and dungeons, not for continuous terrain.

### Costs

Clipmap rings: a fixed vertex count per ring (tens of thousands), so the cost is fixed and predictable, with the height texture sampled per vertex. Tessellation and quadtrees cost more CPU or more GPU depending on the choice. None measured here.

## Water

### Surface models

- **Gerstner waves** (sums of analytic sine waves in the vertex shader). Cheap, controllable, and recognisable. Used in many games for the open-water surface (*memory*; Gerstner 1809, the wave family).
- **FFT ocean** (Tessendorf, *Simulating Ocean Water*, SIGGRAPH 2001 course notes, **memory**). A spectrum (Phillips or JONSWAP) sampled over frequency, transformed to space each frame with an inverse FFT. Gives realistic, statistically correct ocean waves with cascades for detail. Costs an FFT per cascade per frame; the GTX 1050 handles a few cascades (*memory*; to measure).
- **Height and normal from texture** for rivers and lakes: scrolling normal maps with flow fields (*memory*).

### Shading water

- **Fresnel** (Schlick, `materials.md`): reflectance rises at grazing angles; reflections from a cube map or screen-space reflections.
- **Refraction and absorption**: sample the opaque colour behind the surface with a distorted UV, and attenuate by depth (Beer–Lambert, *memory*). GPU Gems 2 chapter 18, *Using Vertex Texture Displacement for Realistic Water Rendering*, and chapter 19, *Generic Refraction Simulation* (**checked** in the CD index), describe the displacement and the refraction. The refraction pass is the one in `graphics/transparency.md`.
- **Foam**: from wave steepness or from the depth difference at shorelines (intersection foam, *memory*).
- **Caustics**: projected animated texture on the seabed (*memory*).

### Shorelines and interaction

Depth from the opaque buffer gives shoreline depth for foam and for colour change. Interaction (boats, objects in water) uses a displacement or a simulated wake, usually a separate texture (*memory*).

### Water in the simulation

Water affects gameplay (buoyancy, drag, swimming) and must be deterministic in the simulation (`research/core/loop-and-time.md`). Visual waves are cosmetic and can use float precision freely; the buoyancy queries must use the same analytic function the physics uses (Gerstner is analytic, which makes this simple; an FFT surface needs a height lookup, and the lookup must be a deterministic function of time).

## What we take

1. **Terrain:** geometry clipmaps for the first terrain, with the morph and skirts from the start, tested for cracks at ring boundaries with a fixed camera path.
2. **Terrain materials:** splat maps with triplanar projection (already in the renderer).
3. **Procedural heightfields:** fBm noise and hydraulic erosion as a tool, outside the runtime.
4. **Water:** Gerstner waves first (analytic, deterministic for buoyancy), Fresnel and refraction from the transparency pass, shoreline foam from depth. FFT ocean as a later measured option.
5. **Measurements:** clipmap vertex count and frame time at 5, 10 and 20 km view distance; water shading time at 1080p on the reference GPU.
