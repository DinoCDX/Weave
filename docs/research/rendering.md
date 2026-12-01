# Rendering research

Each entry: what it does, the source, how it maps onto WeaveEngineX, and a sketch of the core of the method. Sketches show the idea, not tested code.

Citation status: **checked** means confirmed by search or by reading the source; **memory** means written from knowledge and not yet confirmed. `sources.md` has the status of every entry.

Priority is set in `../plan.md`. Each item becomes a checklist entry when it starts, and a decision record when it lands.

## 1. Lighting: clustered and forward+

**Source:** Olsson, Billeter, Assarsson, *Clustered Deferred and Forward Shading*, HPG 2012 (memory). Harada, McKee, Yang, *Forward+: Bringing Deferred Lighting to the Next Level*, Eurographics 2012 short paper (memory). Godot's implementation of the same family is checked (`servers/rendering/renderer_rd/forward_clustered/`).

**Status here:** implemented (`weave-eye/src/cluster.rs`). Remaining gap: lists are built on the CPU every frame; the next step is building them on the GPU.

**Core idea:** divide the view frustum into a grid of clusters (tiles in screen space, exponential slices in depth), assign each light to the clusters its bounding sphere touches, and shade each pixel against only its cluster's lights.

**Sketch (cluster slice index):**

```rust
// Exponential depth slicing (Olsson et al. 2012, eq. 3 style).
fn slice_for_depth(z: f32, near: f32, far: f32, slices: u32) -> u32 {
    let s = (z / near).ln() / (far / near).ln() * slices as f32;
    (s.max(0.0) as u32).min(slices - 1)
}
```

**Next step:** build the light lists in a compute pass. Sketch of the assignment loop:

```wgsl
// One thread per (cluster, light); append light index with an atomic counter.
@compute @workgroup_size(64)
fn assign(@builtin(global_invocation_id) id: vec3<u32>) {
    let light = lights[id.x];
    let cluster_range = sphere_cluster_range(light.position, light.range);
    for (var c = cluster_range.min; c < cluster_range.max; c++) {
        let slot = atomicAdd(&cluster_counts[c], 1u);
        if (slot < MAX_PER_CLUSTER) { cluster_lists[c * MAX_PER_CLUSTER + slot] = id.x; }
    }
}
```

## 2. Culling and GPU-driven rendering

**Sources:**
- Haar and Aaltonen, *GPU-driven rendering pipelines*, SIGGRAPH 2015 Advances course (**checked**: author and venue, from a bibliography). The production reference for GPU-driven culling and indirect draws.
- Karis, Stubbe and Wihlidal, *Nanite – A Deep Dive*, SIGGRAPH 2021 Advances course (**checked**). Cluster hierarchies, and software and hardware rasterisation of small triangles.
- Greene, Kass and Miller, *Hierarchical Z-Buffer Visibility*, SIGGRAPH 1993 (memory). The Hi-Z idea.
- Wihlidal, *Optimizing the Graphics Pipeline With Compute*, GDC 2016 (**checked**: the title and session on GDC Vault). Its per-triangle and cluster culling is described on the slides as "AMD GCN-centric"; a developer thread from the same year notes that NVIDIA hardware of the time handled async compute differently. On our GTX 1050 (Pascal) the techniques transfer as ideas, not as tuned numbers.

**Status here:** frustum, Hi-Z, two-phase occlusion, discrete LOD, and GPU culling are in place. Remaining: indirect draw from GPU-written buffers across all batches, and cluster-based LOD (meshlets).

**Hi-Z test (sketch):**

```wgsl
// Conservative occlusion test of an AABB against a max-depth pyramid.
fn occluded(aabb_min: vec3<f32>, aabb_max: vec3<f32>) -> bool {
    let rect = project_aabb_to_screen(aabb_min, aabb_max); // pixel rect + nearest depth z
    let level = i32(ceil(log2(max(rect.size, 1.0))));       // pyramid level covering the rect
    let far_depth = max(max(sample_hiz(rect.corner00, level), sample_hiz(rect.corner10, level)),
                        max(sample_hiz(rect.corner01, level), sample_hiz(rect.corner11, level)));
    return rect.nearest_z > far_depth;                       // behind everything in the rect
}
```

**Meshlets (sketch of the data layout):** split each mesh into clusters of up to 64 triangles, store a bounding sphere and a cone normal per cluster, and cull clusters before rasterising. The cone test lets back-facing clusters be skipped:

```rust
struct Meshlet { sphere: [f32; 4], cone_axis: [f32; 3], cone_cutoff: f32, first_index: u32, index_count: u32 }
// Cull if dot(view_dir, cone_axis) > cone_cutoff (the whole cluster faces away).
```

## 3. Shadows

**Cascaded shadow maps:** Engel, *Cascaded Shadow Maps*, ShaderX5, 2006 (memory). Zhang, Fernando, Liu, *Parallel-Split Shadow Maps for Large-Scale Virtual Environments*, VRST 2006 (memory; choose split distances by a blend of uniform and logarithmic).

**Split distances (sketch):**

```rust
// PSSM split: lambda blends uniform (0) and logarithmic (1) splits.
fn splits(near: f32, far: f32, cascades: u32, lambda: f32) -> Vec<f32> {
    (1..=cascades).map(|i| {
        let f = i as f32 / cascades as f32;
        let log = near * (far / near).powf(f);
        let uni = near + (far - near) * f;
        lambda * log + (1.0 - lambda) * uni
    }).collect()
}
```

**Soft shadows:** Fernando, *Percentage-Closer Soft Shadows*, NVIDIA whitepaper 2005. A blocker search estimates the penumbra width from the distance to the occluder, then a PCF filter of that width is applied. Variance shadow maps (Donnelly and Lauritzen, *Variance Shadow Maps*, I3D 2006) trade light bleeding for cheap filtering; we would keep PCF unless bleeding is measured as acceptable.

**Penumbra width (sketch):** `penumbra = light_size * (d_receiver - d_blocker) / d_blocker`.

**Point and spot shadows:** cube maps for point lights (six renders), a single perspective map for spot lights. Cost scales with the number of shadow casters, so they need a budget and a cache like the directional shadow cache we already have.

## 4. Ambient occlusion

**SSAO:** Bavoil and Sainz, *Screen Space Ambient Occlusion*, NVIDIA developer article 2008 (memory). **HBAO:** Bavoil, Sainz, Dimitrov, *Image-Space Horizon-Based Ambient Occlusion*, SIGGRAPH 2008 talk (memory). **GTAO:** Jimenez et al., *Practical Realtime Strategies for Accurate Indirect Occlusion*, SIGGRAPH 2016 course (memory).

**Status here:** SSAO with 8 samples and a depth-aware blur. GTAO is the planned replacement, because it integrates visibility over a cosine-weighted hemisphere in a way that stays stable with fewer samples.

**GTAO core (sketch):** for each direction, find the horizon angles on both sides of the view vector, integrate the visible arc weighted by the normal's cosine, and average over directions.

## 5. Global illumination

**Probes first:** irradiance stored per probe as spherical harmonics (Ramamoorthi and Hanrahan, *An Efficient Representation for Irradiance Environment Maps*, SIGGRAPH 2001). Unity's light probes and Unreal's volumetric lightmaps use this family. Sample the nearest probes with trilinear weights.

**DDGI:** Majercik, Guertin, Nowrouzezahrai, McGuire, *Dynamic Diffuse Global Illumination with Ray-Traced Irradiance Fields*, JCGT 2019. Probes are updated by tracing rays; visibility is stored to avoid light leaking. Needs ray tracing for the update, so it is not usable on the GTX 1050 target without a software fallback.

**Reservoir resampling for direct light:** Bitterli et al., *Spatiotemporal Reservoir Resampling for Real-Time Ray Tracing with Dynamic Direct Lighting*, SIGGRAPH 2020. Relevant when we have many lights and ray tracing; out of reach on the reference GPU.

**Baked lightmaps:** need UVs, a lightmap packer, and a bake. Our per-vertex baked AO is the step before this.

## 6. Image-based lighting

**Source:** Karis, *Real Shading in Unreal Engine 4*, SIGGRAPH 2013 course notes. The split-sum approximation: prefilter the environment map for each roughness level, and precompute the BRDF's scale and bias into a 2D lookup texture.

**Sketch:**

```wgsl
// Split-sum: environment term ≈ prefiltered(R, roughness) * (F0 * brdf.x + brdf.y)
let prefiltered = textureSampleLevel(prefilter_map, s, R, roughness * max_mip);
let brdf = textureSampleLevel(brdf_lut, s, vec2(NdotV, roughness), 0.0).rg;
let specular_ibl = prefiltered * (F0 * brdf.x + vec3(brdf.y));
```

Our current environment reflection is a two-colour gradient. This replaces it.

## 7. Post-processing

Bloom: a bright-pass, a downsample chain with a 13-tap filter (Jimenez, *Next Generation Post Processing in Call of Duty: Advanced Warfare*, SIGGRAPH 2014) and an upsample with tent filtering. Auto exposure: a log-luminance histogram over the frame, averaged and adapted over time.

## 8. Vegetation

**Source:** Kurt Pelzer (Piranha Bytes), *Rendering Countless Blades of Waving Grass*, GPU Gems (2004), Part I, Natural Effects, chapter 7 (**checked**; it is in the first GPU Gems volume, not GPU Gems 3). The chapter builds a texture of many grass blades drawn as a few polygons, and compares three animation strategies (CPU per cluster, GPU per vertex, GPU per grass object). GPU Gems 2, chapter 1 (checked) builds on it. Wind as a vertex displacement that depends on world position and height above the root, with a smooth noise field.

**Sketch:**

```wgsl
// Wind bend: height^2 keeps the root fixed and bends the tip.
let h = in.position.y;                       // blade height, root at y = 0
let gust = sin(time * 1.7 + world.x * 0.3) * 0.5 + 0.5;
let offset = wind_dir * gust * wind_strength * h * h;
out.world = world + vec3(offset.x, 0.0, offset.z);
```

Ghost of Tsushima's grass is described in Wohllaib, *Procedural Grass in 'Ghost of Tsushima'*, GDC 2021 (**checked**, title and speaker). Per-blade generation on the GPU, with each blade's appearance and animation set procedurally, lets acres of grass fit in memory and performance limits. Blades that face the camera are stretched in view space, and bent by their height; a public reimplementation cites the talk for this (checked). We will build the same structure: an instance buffer per chunk, LOD by distance, and impostors beyond a threshold. Far-distance replacement by authored texture is reported in a community thread and is marked to verify against the talk.

## 9. Materials

See `materials.md`.

## 9a. Global illumination without baking (Lumen)

Wright, Narkowicz and Kelly, *Lumen: Real-time Global Illumination in Unreal Engine 5*, SIGGRAPH 2022 Advances course (**checked**). The design is a surface cache, screen tracing, software ray tracing against a global signed distance field, and final gather with radiance caching (Wright, SIGGRAPH 2021 course, checked). Its published reasoning is the most useful public guide for choosing between probes and a cache: indirect light is computed at low resolution and filtered in time, and reflections use the same cache. We plan to measure a probe system against this design before choosing one.

## 10. Measurement

Every technique above lands with: a benchmark entry (command, hardware, result), a test where possible, and a decision record stating what was kept, changed, or rejected.
