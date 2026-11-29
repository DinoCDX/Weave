# Virtual shadow maps and voxel lighting

## About "Ptero engine"

No engine named Ptero with virtual shadow maps or voxel lights was found in the sources searched. The closest match is a third-party plugin, **Pterosoft studio's VoxelGI**, for Unreal Engine 5 (listed on the Unreal Engine forums). It describes voxelising the scene each frame, lighting the volume, cone-tracing indirect light, and a sparse voxel octree in 8×8×8 bricks, following CryEngine's SVOGI. Its claims are the plugin's own; none were independently checked, and it targets UE 5.8 (*secondary*). It is a useful example of the technique below, not a reference for it.

If you meant a different engine, send its name or a link and it will be researched in the same way.

The two techniques you named are well documented and are covered here.

## Virtual shadow maps (VSM)

**The idea.** A single very large virtual shadow map (for example 16384 by 16384 texels) is split into fixed-size pages. Pages are allocated only where the camera sees shadow receivers, and their resolution follows the on-screen size of the receiver. Memory is bounded by a physical page pool, and quality is matched to the screen.

**Sources (status).**

- Andrew Lauritzen and Ola Olsson, *Virtual Shadow Maps in Fortnite Battle Royale Chapter 4* (Epic Games tech blog, **checked**). Describes page caching across frames, the reprojection of cached pages when the sun moves, invalidation when deforming geometry (trees) moves, a *coarse pages* map covering the whole frustum for volumetric effects, and the cost of non-Nanite objects overlapping many pages. Their design decision: cache directional light pages only partly (a switch forces invalidation of directional pages), because the sun moves continuously.
- Ola Olsson, Markus Billeter, Erik Sintorn, Viktor Kämpe, Ulf Assarsson, *More Efficient Virtual Shadow Maps for Many Lights*, IEEE Transactions on Visualization and Computer Graphics, 2016, DOI 10.1109/TVCG.2015.2418772 (**checked**: the paper's abstract and introduction; the invited-paper version). Shadow maps for hundreds of lights with bounded memory, using hardware-supported virtual cube maps and a method to choose each light's shadow-map resolution quickly. The paper also exploits static lights and geometry to reduce re-rendering.
- Olsson, Sintorn, Kämpe, Billeter, Assarsson, *Efficient Virtual Shadow Maps for Many Lights*, I3D 2014 (**checked**: the preview paper, same group). The earlier version of the same line of work.
- Software VSM for single lights, with bounded memory, is cited in the TVCG paper as [11]–[13] (*memory* for those references).

**Core mechanics (sketch).**

```rust
// Page allocation for a virtual shadow map (sketch after Lauritzen and Olsson).
// A page covers a fixed texel region of the virtual map; allocate it when the camera
// sees a receiver that projects into it, at the mip that matches screen size.
fn wanted_mip(world_texel_size: f32, screen_pixel_size: f32) -> u32 {
    (screen_pixel_size / world_texel_size).log2().max(0.0).floor() as u32
}
fn page_key(light: u32, mip: u32, x: u32, y: u32) -> u64 {
    ((light as u64) << 40) | ((mip as u64) << 32) | ((y as u64) << 16) | x as u64
}
// Reuse a cached page only if every source page it depends on was mapped last frame.
fn can_reuse(page_sources: &[u64], last_frame_mapped: &HashSet<u64>) -> bool {
    page_sources.iter().all(|k| last_frame_mapped.contains(k))
}
```

**What it costs and what it needs.** Page tables, a feedback pass to find which pages are needed (the camera's depth or a visibility buffer), per-page culling, and a cache with invalidation. The Olsson papers and Epic's post all describe the same parts. Compared with our current single 2048 cascade (`D-118`), the page system removes the fixed-resolution compromise but needs the GPU-driven culling we already have (`weave-eye`) plus page bookkeeping.

**Where it fits.** Our directional shadow is one cascade with a 44-unit box and PCF. VSM replaces that with page-resolved shadows across the whole view distance. It is a reasonable target after cascaded shadows (`gpu-gems.md`, PSSM), and the many-lights result is a reason to plan for point and spot shadows in the same page pool.

## Voxel lighting

Voxel lighting covers three related families: voxel cone tracing (diffuse and glossy indirect light), voxel-based shadows and occlusion, and voxel storage for dynamic lighting volumes.

### Voxel cone tracing (VCT)

**Source.** Cyril Crassin, Fabrice Neyret, Miguel Sainz, Simon Green, Elmar Eisemann, *Interactive Indirect Illumination Using Voxel Cone Tracing*, Computer Graphics Forum 30(7), Pacific Graphics 2011, DOI 10.1111/j.1467-8659.2011.02063.x (**checked**). The paper builds a sparse voxel octree from the scene mesh each frame, stores lit radiance in a mipmapped octree, and gathers indirect light by tracing a few cones over the hemisphere, which samples coarser mips as the cone widens. Two bounces, diffuse and glossy, 25 to 70 fps on a GTX 480 (**checked**, figure caption). The same paper uses the cones for ambient occlusion.

Earlier base: Crassin, Neyret, Lefebvre, Eisemann, *GigaVoxels: Ray-Guided Streaming for Efficient and Detailed Voxel Rendering*, I3D 2009 (**checked** as a reference in the 2011 preview).

**Mechanics (sketch).**

```rust
// One cone of the final gather: step along the cone and sample coarser mips as it widens.
fn trace_cone(origin: Vec3, dir: Vec3, aperture: f32, max_dist: f32, octree: &Octree) -> Vec4 {
    let (mut acc, mut occl) = (Vec4::ZERO, 0.0);
    let mut t = voxel_size_at_origin;
    while acc.w < 0.95 && t < max_dist {
        let diameter = (2.0 * aperture * t).max(voxel_size_at_origin);
        let mip = (diameter / voxel_size_at_origin).log2();
        let s = octree.sample(origin + dir * t, mip);     // pre-filtered radiance + opacity
        let a = (1.0 - acc.w) * s.w;
        acc += Vec4::from((s.xyz() * (1.0 - acc.w), a));
        t += diameter * 0.5;                              // step proportional to cone width
    }
    acc
}
```

**Trade-offs.** Voxelising every frame costs bandwidth and atomics. The paper avoids a full rebuild by updating only what changed (*checked* in the 2011 paper's description of the on-the-fly octree). Light leaking through thin walls and blurry indirect light are the known artifacts; both follow from the voxel resolution.

### Voxel global illumination in products

- **CryEngine SVOGI** (*memory*). Crassin's sparse voxel octree approach shipped in CryEngine's Sparse Voxel Octree Global Illumination. The Pterosoft plugin follows that layout (*secondary*).
- **NVIDIA VXGI** (*memory*). A commercial voxel GI library for game engines, based on the same family.
- **Unreal Engine voxel-based GI** (*memory*). Unreal's experimental voxel GI modes in earlier versions. Lumen, which replaced them, is in `engines.md` (*checked*).

### Layered reflective shadow maps (voxel visibility with 2D radiance)

**Source.** Masamichi Sugihara, Randall Rauwendaal, Marco Salvi, *Layered Reflective Shadow Maps for Voxel-based Indirect Illumination*, High Performance Graphics 2014 (**checked**: the paper, Intel). Voxels store only one byte of occupancy, used for visibility. Radiance is stored in *layered reflective shadow maps*: 2D maps from the light's view that can be pre-filtered, so the voxel grid stays small. This avoids the "fat" voxels of VCT, which carry many attributes per voxel.

**Why it matters for us.** It is a bounded-memory way to get voxel indirect light. The slim-voxel idea (store only occupancy in the grid) is the one to borrow.

### Voxel shadows and occlusion (secondary)

Teardown (Tuxedo Labs, 2022) uses voxel traversal for lighting and a separate shadow voxel structure, reported in a German hardware analysis as an octree of one-bit shadow voxels (*secondary*; see `games.md`). Voxel occlusion is the same idea applied to shadows: a voxel grid as the world's occluder, traced for each light.

## What we take

1. **Virtual shadow maps, phased.** First, a page pool and a page table for the directional light, with the cascade replaced by pages (Lauritzen and Olsson, checked). Second, the many-lights extension for point and spot shadows (Olsson et al., checked). Each step needs a benchmark on the GTX 1050 and a decision record. The current single cascade stays until the pages beat it.
2. **Page caching with the dependency rule.** Reuse a page only if every page it depends on was mapped last frame (the rule in Epic's post, checked). Cache directional pages only with a measured benefit, since the sun moves.
3. **Voxel lighting as a research track, not a feature.** VCT (Crassin 2011, checked) and slim-voxel LRSM (Sugihara 2014, checked) are the candidates. Measure one on the reference GPU before choosing: indirect light quality per millisecond against our baked and screen-space options.
4. **Voxel occluders for shadows** only if the measurement favours them over shadow pages.

## Open questions

- Does the page cache survive our dynamic deforming vegetation (Epic's invalidation problem for trees, checked)? Settle with a test scene with moving foliage.
- What voxel resolution keeps light leaks acceptable at the scales our scenes use? Settle by rendering the same scene at three resolutions and comparing against a reference.
- Does the Pterosoft plugin's claimed performance hold on comparable hardware? Settle only by running it; until then its numbers are not evidence.
