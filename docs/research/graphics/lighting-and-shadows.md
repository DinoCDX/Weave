# Lighting and shadows: the full survey

This document covers how a real-time renderer lights a scene and shades its shadows, from the light model to the filtering, and what each choice costs. It complements `shadows-and-voxel-lighting.md` (virtual pages and voxels) and `rendering.md` (the priority list).

## 1. Light types

- **Directional** (the sun): parallel rays, one direction, a shadow frustum that covers the view. Needs cascades or pages for distance (section 5).
- **Point**: radiates in all directions from a point. Shadows need six faces (a cube map) or a dual-paraboloid map.
- **Spot**: a cone. One perspective shadow map.
- **Area**: a surface that emits. The physically correct choice; the hardest to shade in real time, covered next.

## 2. Area lights: linearly transformed cosines

Shading a physically based surface with a polygonal light means integrating the BRDF over the polygon's solid angle. Analytically that is intractable for glossy materials.

**Source.** Eric Heitz, Jonathan Dupuy, Stephen Hill, David Neubelt, *Real-Time Polygonal-Light Shading with Linearly Transformed Cosines*, ACM TOG 35(4), SIGGRAPH 2016 (**checked**: the SIGGRAPH history listing and the authors' repository). Their idea: approximate a GGX lobe by a cosine distribution pushed through a 3×3 linear transform M. Because a linearly transformed cosine integrates over a polygon as a clamped cosine integrates over the transformed polygon, the integral has a closed form (a form-factor-style polygon integral). The approximation is a lookup table of matrices (fitted per roughness and view angle) and a normalisation term.

**Sketch (shape of the evaluation; the table fits are in the authors' code).**

```wgsl
// LTC area light evaluation, one polygon (sketch after Heitz et al. 2016).
let m_inv = ltc_matrix_lookup(roughness, n_dot_v);      // fitted 3x3 inverse, per roughness and angle
let v_points = transform_polygon(light_polygon, m_inv); // vertices in the cosine's space
let form_factor = polygon_form_factor(v_points);        // closed-form clamped-cosine integral
let spec = ltc_norm(roughness, n_dot_v) * form_factor;  // normalisation from a second table
```

**Follow-ups.** Heitz and collaborators extended the framework to linear lights and to line and disk lights (**checked**: the 2017 SIGGRAPH course listing and the Unity blog post). The authors published a reference implementation (`selfshadow/ltc_code`, **checked**), which states that its tables differ in parameterisation from the paper's.

**Cost.** Per light per pixel: a few table lookups and a polygon clip. Many area lights cost more than many point lights, so area lights belong in the many-light culling of section 7.

**Our position.** The renderer shades point and directional lights only. LTC is the path to area lights; the reference implementation is the starting data.

## 3. Shadow sampling: the basic test

A shadow map stores the depth of the nearest occluder from the light. The shadow test compares a fragment's depth with the stored depth. Binary results alias: stair-stepped edges and shimmering at distance.

**Bias.** Depth comparison needs a bias to avoid self-shadowing ("shadow acne"). Constant bias pushes too little at grazing angles and too much up close. **Slope-scaled bias** and **normal offset** (move the sample point along the surface normal by a texel-size-dependent distance before the lookup) are the common fixes (*memory*; standard in shipping renderers, and the normal-offset form is widely documented).

## 4. Filtered shadow maps

Filtering the shadow *result* (not the depth) is what softens edges. The non-linearity of the comparison makes this a problem: averaging binary results is not the same as the result of averaging depth (Anne Thom's 2008 dissertation, Saarland, *Efficient Shadow Map Filtering*, **checked** in its text, lays out that problem).

| Technique | Source | Stores per texel | Filter | Artifacts | Status here |
|---|---|---|---|---|---|
| PCF (percentage-closer filtering) | Reeves, Salesin, Cook, SIGGRAPH 1987 (*memory*) | depth | comparison average | banding at large kernels, cost | implemented (4 taps) |
| PCSS | Fernando, NVIDIA whitepaper 2005 (*memory*; GPU Gems 2 ch. 17 is a related branching method, **checked**) | depth | blocker search, then variable PCF | cost of the search | not built |
| Variance shadow maps | Donnelly, Lauritzen, I3D 2006 (*memory*) | depth, depth² | Chebyshev bound | light bleeding | not built |
| Summed-area VSM | Lauritzen, GPU Gems 3 ch. 8 (**checked**) | as VSM | summed-area table, arbitrary rectangles | bleeding, memory | not built |
| Exponential shadow maps | Annen et al., 2008 (**checked**: the paper's title and authors; *memory* for venue) | exp(c·z) | linear filter | edge quality at high c | not built |
| Moment shadow maps | Peters, Klein, I3D 2015 (**checked**) | four moments | linear filter, Hamburger-style bound | less bleeding; banding and leaking at high depth complexity (**checked** in the 2023 paper below) | not built |
| Neural shadow mapping | arXiv 2301.05262 (**checked**: title and the statement about moment shadow maps) | learned from depth neighbourhood | learned composition | the paper's own evaluation | research |

**Moment shadow mapping.** Peters and Klein, *Moment Shadow Mapping*, I3D 2015 (**checked**: the abstract and the publication listing). It stores four moments of depth in the filter kernel (64 bits per texel, 16-bit quantisation) and uses the moment problem to bound the fraction of the kernel that is lit. One shadow-map sample per fragment; any linear texture filter works on the moments. Their follow-up for soft shadows and translucent occluders (*Beyond Hard Shadows*, I3D 2016, **checked**) and Peters' dissertation (Bonn, 2017, **checked**) extend it. The 2023 *Neural Shadow Mapping* paper calls moment shadow maps "the state of the art" of statistical filtering and names their remaining banding, aliasing, and leaking in scenes with high depth complexity (**checked**).

**Sketch of the moment test (after Peters and Klein; the bound computation is in the paper).**

```wgsl
// Moment shadow test, sketch: moments b = (b1, b2, b3, b4) filtered linearly, depth z.
let b = textureSample(moment_map, s, uv);     // filtered moments over the kernel
let shadow = moment_bound(b, depth_z);         // fraction lit, in [0, 1]; bound from the moment problem
```

**Choosing.** For hard-edged filtered shadows at a fixed budget, moment maps are the best studied option; for soft shadows whose penumbra depends on blocker distance, PCSS (the physical penumbra) is the reference; and for distance and large scenes, the page approach of `shadows-and-voxel-lighting.md` decides resolution before filtering.

## 5. Cascades and pages

- **Cascaded shadow maps (CSM).** The view frustum is split into depth ranges, each with its own shadow map. Split positions follow the practical split scheme (Zhang, Sun, Nyman, GPU Gems 3 ch. 10, **checked**; the formula is in `rendering.md`). Four cascades are the common choice; the cascade boundary is the usual place for a visible seam, handled by blending between cascades.
- **Virtual shadow maps.** Pages allocated by screen need (Lauritzen, Olsson, Epic, **checked**; see `shadows-and-voxel-lighting.md`).

## 6. Contact shadows and screen-space shadows

Shadow maps miss small detail: a shadow map texel covers a patch of the scene, so a contact shadow where a hand touches a table is blurry or absent. **Screen-space contact shadows** ray-march the depth buffer from each pixel toward the light for a short distance (*memory*; the technique is standard in shipping renderers and documented in engine material; Mittring's Crysis material and Unreal's contact shadows are the common references, *memory*). It is cheap, screen-space, and fails when the occluder is off screen or behind the camera. It is a complement to shadow maps, never a replacement.

```wgsl
// Screen-space contact shadow, sketch: march depth toward the light for a short distance.
var occlusion = 0.0;
var p = world_pos_from_depth(uv, depth);
for (var i = 0u; i < STEPS; i++) {
    p += light_dir_view * STEP_LEN;
    let d = depth_at(project(p));
    if (d < view_depth_of(p) - THICKNESS) { occlusion = 1.0; break; }
}
```

## 7. Ray-traced shadows

With hardware ray tracing, a shadow ray from the surface to the light gives exact hard and soft shadows (for area lights, sampled); no bias problems and no resolution limit. Cost: a ray per light per pixel, and denoising for soft shadows (SVGF and its successors, `recent.md`). Not available on the GTX 1050 (Pascal has no ray tracing hardware, *memory*); a software ray tracer against the voxel or SDF representation (`games.md`, Teardown; Lumen's software tracing, `engines.md`) is the fallback.

## 8. Many lights

Culling lights per pixel or per cluster is the other half of lighting cost. The methods:

- **Clustered and Forward+** (Olsson, Billeter, Assarsson, HPG 2012; Harada, McKee, Yang, Eurographics 2012; *memory*). Lights listed per cluster of the view frustum. Implemented here (`cluster.rs`).
- **Light trees and stochastic light culling** (Conty Estevez and Kulla, *Importance Sampling of Many Lights with Adaptive Tree Splitting*, 2018, and Moreau et al., *Stochastic light culling*, 2019; *memory*): choose a few lights per pixel by importance, then denoise. The scalable path for hundreds of area lights.
- **ReSTIR** (Bitterli et al., SIGGRAPH 2020, `recent.md`): reservoir resampling of candidate lights, reusing samples across pixels and frames. The state of the art for many lights with ray tracing.

## 9. Environment and sky lighting

- **Image-based lighting with the split sum.** Karis, SIGGRAPH 2013 course (**checked** in `sources.md` as an entry; the split-sum approximation is in `materials.md`). Prefiltered environment mips for specular, an irradiance representation for diffuse.
- **Spherical harmonics** for diffuse irradiance: nine coefficients (order 2) capture low-frequency environment light. Ramamoorthi and Hanrahan, *An Efficient Representation for Irradiance Environment Maps*, SIGGRAPH 2001 (*memory*). Used for probes and sky (`research/rendering.md`).
- **Atmosphere.** Hillaire, *A Scalable and Production Ready Sky and Atmosphere Rendering Technique*, EGSR 2020 (*memory*): precomputed transmittance and multiple scattering lookup tables that drive the sky and the sun's colour. Relevant to the outdoor scenes the Ghost of Tsushima material (`engines.md`) describes.
- **Volumetric fog and light shafts.** Wronski, *Volumetric Fog*, SIGGRAPH 2014 Advances course (*memory*): a froxel grid (frustum-aligned voxels) with lighting accumulated and integrated along the view, sharing clustered light lists.

## 10. Costs on the reference GPU

Not measured for WeaveEngineX. The priority order, from the cost the research implies:

1. Shadow filtering (moment or PCSS) per directional and spot light: one sample plus a lookup, cheap; the cost is the shadow map resolution and its rendering.
2. Cascades or pages: rendering cost grows with the number of cascades and the caster count (the shadow LOD and cache already address this).
3. Area lights (LTC): table lookups per light per pixel; scales with the number of area lights.
4. Contact shadows: a screen-space march per pixel; a fixed step budget.
5. Ray-traced shadows: out of reach on the reference GPU.

## What we take

1. **Moment shadow maps** as the next filtered shadow option for the directional light, after cascades, with a benchmark against the current four-tap PCF on the same scene: quality at the same memory, and time per frame.
2. **PCSS** as the soft-shadow reference for spot and directional lights, where the penumbra must widen with distance. Its blocker search gives a physical penumbra estimate.
3. **Normal-offset bias and slope-scaled bias** before any filter change; test with a flat plane at grazing angles, where acne shows.
4. **LTC area lights**, using the authors' tables, with the clustered light lists extended to area lights. Test: a diffuse white-furnace test for an area light of known solid angle.
5. **Screen-space contact shadows** as a complement, with a step budget and a test that the march never reads outside the depth buffer.
6. **Split-sum IBL, SH irradiance, and the Hillaire sky** as the environment-lighting path, after the material pipeline (`materials.md`).
7. **Stochastic light culling** as the scalable path for area-light-heavy scenes, after LTC; ReSTIR only with ray tracing.

## Measurement plan

- The same scene (the showcase and an outdoor scene) rendered with each shadow option; GPU time per pass, peak memory, and a reference image compared for banding and light leaking (images at fixed camera angles).
- A flat-plane acne test at 10 degrees, 45 degrees, and grazing angles for each bias option.
- An area-light energy test: a white diffuse plane under an area light of known solid angle, compared with the analytic irradiance.
