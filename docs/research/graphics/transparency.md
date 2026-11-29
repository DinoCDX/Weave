# Transparency

Transparency is hard in real-time rendering for one reason: the over operator does not commute, so the order in which transparent surfaces are drawn changes the picture. Every technique below is a choice about that problem.

## The over operator and why order matters

Compositing a transparent colour `c` with alpha `a` over a background `b` is `out = c·a + b·(1 − a)`. Applying two layers in different orders gives different results unless one of them is opaque or additive. Sorting the layers back to front is the exact solution, and the rest of this document is about avoiding or approximating it.

## Techniques

### 1. Sorting by object (forward)

Sort objects back to front by their centre or bounding box and draw them in that order. Cheap and exact for non-intersecting objects. It fails for large objects, for intersecting objects, and for any case where one object is partly in front of and partly behind another. It is the default in most engines (*memory*).

### 2. Depth peeling

Render the scene repeatedly, each pass keeping the nearest surface not yet drawn; composite the layers in order. Exact, but the cost is one scene pass per layer. Cass Everitt, *Interactive Order-Independent Transparency*, NVIDIA, 2001 (**checked**: cited in the Wikipedia article on order-independent transparency, which lists it as the first OIT reference). Dual depth peeling by Louis Bavoil and Kevin Myers (2008) peels the nearest and the farthest layers in one pass, halving the passes (**checked**: a WebGPU research notebook describes dual depth peeling as introduced by Bavoil and Myers in 2008).

### 3. Per-pixel linked lists

Store every fragment of each pixel in a linked list in a GPU buffer, then sort and composite the list in a final pass. Exact up to the list length and memory. Requires atomic operations on image or buffer memory and a buffer whose size is set in advance. Yang, Hensley, Grün, Tatarinov, *Real-Time Concurrent Linked List Construction on the GPU*, Computer Graphics Forum 2010 (*memory*). The main cost is memory: a fragment record per overdrawn pixel.

### 4. Weighted blended order-independent transparency (WBOIT)

**Source.** Morgan McGuire and Louis Bavoil, *Weighted Blended Order-Independent Transparency*, Journal of Computer Graphics Techniques 2(2), 2013, pages 122–141 (**checked**: the paper's bibliographic details, and the implementations that cite it).

**Idea.** Replace the over operator with a commutative sum, so draw order does not matter. Two render targets accumulate, per pixel, a weighted sum of the premultiplied colour and a sum of the alpha product. The weight depends on depth, so nearer fragments dominate. One geometry pass for all transparent surfaces, then a composite with the opaque background.

**Sketch (accumulation and resolve; the weight function is the paper's, tuned per scene).**

```wgsl
// Accumulation pass: write weighted colour and revealage (sketch after McGuire and Bavoil 2013).
struct Accum { @location(0) accum: vec4<f32>, @location(1) reveal: f32 };
fn fragment(color: vec4<f32>, view_depth: f32) -> Accum {
    let w = weight(view_depth, color.a);                  // depth-dependent weight
    var out: Accum;
    out.accum = vec4<f32>(color.rgb * color.a, color.a) * w;
    out.reveal = color.a;                                 // blended multiplicatively, see below
    return out;
}
// Resolve pass: colour = accum.rgb / max(accum.a, eps); alpha = 1 - product(1 - alpha_i),
// the latter kept in the reveal target through a multiplicative blend.
```

**Limits.** The approximation is good for smoke, glass, and light haze. It is not exact: the weight depends on depth, and it is not translation-invariant along the depth axis, so the same scene at a different distance can look different (**checked**: the limitation noted in the 2013 paper and in the critiques that cite it). Weight functions need tuning, and their artifacts (too much or too little contribution from far layers) show in the test scene.

**Implementations.** Cesium adopted it in 2014 for WebGL, because WebGL lacked the atomic operations of linked lists and needed only multiple render targets and floating-point textures (**checked**: Cesium's blog). The sample in NVIDIA's GameWorks library compares it with depth peeling (**checked**).

### 5. Alpha to coverage

With MSAA, a transparent surface writes a coverage mask (its alpha quantised over the samples) instead of blending. Gives order-independent results for foliage and cut-outs, at MSAA cost. Standard for foliage (*memory*).

### 6. Stochastic transparency and screen-door dithering

Each fragment is kept or discarded with probability equal to its alpha, using a noise or ordered dither pattern; temporal accumulation or a denoiser removes the noise. Enderton, Sintorn, Shirley, Luebke, *Stochastic Transparency*, IEEE TVCG 17(8), 2010 (**checked**: cited in the Wikipedia article on order-independent transparency, which lists it with the DOI). Screen-door dithering is the same idea with a fixed pattern. Teardown uses dithering for its transparency (**secondary**, `../games.md`).

### 7. Additive blending

For light-like elements (fire, sparks, glass highlights), the blend `out = out + c·a` is commutative, so no sorting is needed. The cheapest correct option for those effects.

### 8. Refraction

Transparent surfaces that bend light (water, glass) sample the opaque scene behind them at an offset given by the refracted normal. The standard technique is a copy of the opaque colour buffer sampled with a distorted UV. GPU Gems 2 chapter 19, *Generic Refraction Simulation* (**checked**: listed in the CD index), describes the approach. Refraction surfaces are drawn after the opaque pass and before the transparent pass, and they see only opaque geometry.

## Decision guide

| Case | Technique | Cost | Notes |
|---|---|---|---|
| Few large non-intersecting panes (windows) | sort by object | low | the simplest correct case |
| Foliage and cut-outs | alpha to coverage (MSAA) | low | no sorting; needs MSAA |
| Smoke, haze, dust | WBOIT | one pass, two targets | tune the weight on the test scene |
| Fire, sparks, glow | additive | low | no sorting |
| Exact layering needed (rare) | per-pixel linked lists | high memory | last resort |
| Water and glass | refraction pass plus sorting | medium | opaque copy needed |
| Many overlapping transparent surfaces at distance | stochastic with temporal accumulation | medium | noise and a denoiser |

## What we take

1. **Sort by object** as the default, with a test scene of intersecting panes that shows its failure, so the cost of the default is known.
2. **Alpha to coverage** for foliage, once MSAA is in the renderer (it is not yet; check the render target setup first).
3. **WBOIT** for smoke and haze, with a weight function tuned on a fixed test scene and an image comparison against depth peeling as the reference.
4. **Additive blending** for light effects, from the first particle version.
5. **Refraction** for water and glass after the opaque copy exists; it needs the renderer to copy the opaque buffer once per frame.
6. **Linked lists** only if a measured scene needs exact layering and WBOIT is not enough; the memory is the limit.
7. A **test scene** with intersecting panes, smoke, foliage, and a glass pane, rendered by each technique at fixed camera angles, with the artifacts recorded.
