# Temporal techniques and post-processing

## Temporal anti-aliasing (TAA)

TAA shifts the sub-pixel sample position each frame, reprojects the previous frame's result with per-pixel motion vectors, and blends it with the current frame. Over time it approximates supersampling for static content. The lineage:

- **Brian Karis, *High-Quality Temporal Supersampling*, SIGGRAPH 2014 Advances in Real-Time Rendering in Games course** (**checked**: cited by name and course in several checked papers, and the course page). The reference design for games: neighbourhood clamping of the history sample, motion-vector reprojection, and a sharpening filter.
- **Marco Salvi, *An Excursion in Temporal Supersampling*, GDC 2016** (**checked**: the GDC archive link, cited in a published TAA implementation's comments). Variance clipping: clamp the history to the neighbourhood's mean plus or minus gamma times its standard deviation, which removes more ghosting than the min and max box.
- **Yang, Liu, Salvi, *A Survey of Temporal Antialiasing Techniques*, Computer Graphics Forum 39(2), 2020, DOI 10.1111/cgf.14018** (**checked**: the reference in the TAA article). The survey to read before any TAA decision.
- **Marrs, Spjut, Gruen, Sathe, McGuire, *Adaptive Temporal Antialiasing*, HPG 2018** (**checked**: the NVIDIA preprint, DOI 10.1145/3231578.3231579). Adapts the sample count per pixel in ray-traced content.
- **Hasselgren, Munkberg, Salvi, Patney, Lefohn, *Neural Temporal Adaptive Sampling and Denoising*, Computer Graphics Forum 39(2), 2020** (**checked**: the reference in the NVIDIA foveation citation trail). A learned sampler and denoiser in temporal form.
- **Jimenez et al., *Dynamic Temporal Antialiasing and Upsampling in Call of Duty*, SIGGRAPH 2017 and Digital Dragons 2018** (**checked**: the talk titles in Jimenez's published talk list). The production system with dynamic resolution, which is what our dynamic resolution (`weave-eye`) is missing: the history must be sampled at a resolution-independent position.

### The algorithm (sketch)

```wgsl
// TAA resolve (sketch after Karis 2014 and Salvi 2016).
let jitter = halton_sequence(frame % 8) - 0.5;          // sub-pixel offset, applied to the projection
let current = sample_jittered_scene(uv + jitter / resolution);
var nmin = current; var nmax = current; var m1 = current; var m2 = current * current;
for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {   // 3x3 neighbourhood
    let c = scene_at(uv + vec2(f32(x), f32(y)) / resolution);
    nmin = min(nmin, c); nmax = max(nmax, c);
    m1 += c; m2 += c * c;
} }
let mean = m1 / 9.0;
let sigma = sqrt(max(m2 / 9.0 - mean * mean, vec3(0.0)));
let history = textureSample(history, s, uv - motion_vector(uv));
let clamped = clamp(history, mean - GAMMA * sigma, mean + GAMMA * sigma);   // variance clip
let out = mix(clamped, current, 0.1);                                    // 10% new sample
```

Halton sequences give well-spread jitter. The blend weight trades ghosting against noise; Karis's 10% is the usual starting point. Gamma of about 1.0 to 1.25 is the range the community tests use (*memory*; to tune on our scenes).

### Failure modes and their fixes

- **Ghosting** (history from a moving object persists): tighter clamping, or disocclusion detection (compare reprojected depth to the current depth; reject the history where they differ).
- **Flicker on thin geometry** (sub-pixel features that appear and disappear): mitigated by the variance clip and by filtering the jittered input.
- **Blur from the jitter filter**: sharpening after the resolve (Karis's post-sharpen).
- **Transparent surfaces**: the motion vectors of transparent surfaces are often wrong; render them with a separate path or exclude them from history (*memory*).

## Upsampling

Rendering at a lower resolution and reconstructing the full frame from temporal history is now the standard way to trade quality for speed. Three families:

- **Temporal upsampling** (TAAU, Jimenez's dynamic TAA; Karis-style reconstruction) using the same history mechanism.
- **Spatial-temporal upscalers**: AMD FSR 2 and FSR 3 (temporal, open, runs on any GPU; *memory*, to verify the FSR 3 frame generation claims against AMD's documentation).
- **Neural upscalers**: NVIDIA DLSS (tensor cores; the GTX 1050 has none, *memory*). Not available on the reference GPU.

Our dynamic resolution (`weave-eye`'s `dynres.rs`) already scales the render target and upscales with a sharpening filter. Replacing the upscale with a temporal one is the next step. FSR-class quality is the target to measure on the GTX 1050.

## Post-processing

### Tone mapping

Mapping scene luminance (unbounded, HDR) to display range (0 to 1). **John Hable, *Uncharted 2: HDR Lighting*, GDC 2010** (**checked**: the slide deck, Naughty Dog) introduced the filmic curve: a shoulder and a toe, with linear-to-gamma discipline (Hable's first part of the talk is about linear-space lighting and the gamma pipeline). The curve is:

```wgsl
// Hable (Uncharted 2) filmic curve (the ALU form from the 2010 slides, sketch).
fn hable(x: vec3<f32>) -> vec3<f32> {
    let a = 0.15; let b = 0.50; let c = 0.10; let d = 0.20; let e = 0.02; let f = 0.30;
    return ((x * (a * x + c * b) + d * e) / (x * (a * x + b) + d * f)) - e / f;
}
// Normalise by the white point: out = hable(x) / hable(W).
```

ACES fitted curves are the other common choice (*memory*; Narkowicz's fit is widely used and simple). Auto-exposure: average log-luminance over a histogram, adapted over time (*memory*).

### Bloom

**Jorge Jimenez, *Next Generation Post Processing in Call of Duty: Advanced Warfare*, SIGGRAPH 2014 Advances course** (**checked**: the talk and the course page). Jimenez's bloom uses a pyramid of downsampled, filtered levels with a stable, pyramidal filter, which the talk describes as improving temporal stability and robustness; the upsample is a 3×3 tent filter. He also covers separable subsurface scattering and a depth-of-field scheme with separate foreground and background layers and tiled max-CoC (circle of confusion) passes.

### Depth of field and motion blur

Jimenez's talk (above, **checked**) describes the scattering approach: each pixel spreads its colour over its CoC, with separate layers for foreground and background, and a tile-based max-CoC pass to limit the work. Motion blur samples along the per-pixel motion vector (*memory*; the standard approach).

### Colour grading

A 3D lookup table maps input colour to graded output (Selan, GPU Gems 2 chapter 24, **checked** in the chapter list). Stored at 16 or 32 per axis; a trilinear fetch with the LUT's texel centres (*memory*).

## What we take

1. **TAA** with variance clipping, Halton jitter, and motion-vector reprojection, with Salvi's survey and Karis's algorithm as the references. Test scene: a moving thin-wire grid and a foliage scene, with an image comparison against 8x supersampling.
2. **Dynamic resolution with temporal upsampling** replacing the spatial upscale, after TAA is in.
3. **Filmic tone mapping** (Hable) with a white point and auto-exposure from the luminance histogram.
4. **Pyramidal bloom** (Jimenez 2014).
5. **Depth of field** with separate foreground and background layers, after the depth buffer is stable.
6. **LUT colour grading** as the last pass.
7. **Measurements:** TAA GPU time at 1080p, ghosting and flicker scores on the test scene, bloom time per pass.
