# Recent systems (2021 to 2026)

The systems that have changed real-time rendering since the GPU Gems volumes. Each entry says what it is, its source, whether the source was checked, what we would take, and what it would cost us. Where a system is a research technique with no shipping game, it is marked as such.

Status keys: **checked** (source confirmed by search), **memory** (from knowledge, not yet confirmed), **secondary** (press or third-party summary).

## Capture and representation

### 3D Gaussian Splatting (2023)
- **Source:** Kerbl, Kopanas, Leimkühler, Drettakis, *3D Gaussian Splatting for Real-Time Radiance Field Rendering*, ACM Transactions on Graphics 42(4), July 2023, arXiv 2308.04079. SIGGRAPH 2023 Technical Paper Best in Show. **checked**.
- **What it is:** scenes represented as millions of anisotropic 3D Gaussians, optimised from photographs, rendered by a tile-based sorted splat rasteriser at 1080p in real time.
- **Take:** a capture path. Photographed environments become a splat asset that can be shown as a backdrop or a prop. It does not replace meshes: splats have no physics, no collision, and no animation.
- **Cost:** a separate asset type, its own renderer pass, and sorting every frame. Priority: low until a capture workflow is wanted.
- **Follow-up:** the open-source implementation (graphdeco-inria/gaussian-splatting, **checked**) and the many variants since 2023 (*memory*).

### Instant Neural Graphics Primitives (2022)
- **Source:** Müller, Evans, Schied, Keller, *Instant Neural Graphics Primitives with a Multiresolution Hash Encoding*, ACM Transactions on Graphics 41(4), SIGGRAPH 2022. **memory**.
- **What it is:** a small neural network with a learned multiresolution hash table, trained in seconds to represent images, shapes, and radiance fields.
- **Take:** the encoding (a hash grid of features) is the building block of the neural materials below and of any learned texture or field. It is a tool, not a feature.
- **Cost:** training is GPU work and needs a tooling step.

## Materials and textures

### Real-Time Neural Appearance Models (2024)
- **Source:** Zeltner, Rousselle, Weidlich, Clarberg, Novák, Bitterli, Evans, Davidovič, Kallweit, Lefohn, *Real-Time Neural Appearance Models*, ACM TOG 43(3), Article 33, June 2024 (presented at SIGGRAPH 2024), arXiv 2305.02678. **checked**.
- **What it is:** layered film-quality materials baked into learned hierarchical textures plus small neural decoders that output BRDF values and importance-sampled directions. Shown inside a real-time path tracer; the paper reports neural material shaders more than an order of magnitude faster than the layered originals.
- **Take:** the long-term material model: one baked neural representation per material, with anisotropic filtering built in. The paper's graphics priors (shading frames, a microfacet sampling distribution) are worth reading before any design.
- **Cost:** needs tensor operations in the shader (cooperative matrices or FP16 maths) and an offline training step. Not feasible on the GTX 1050 at film quality; a simpler, measured subset may be.

### Random-Access Neural Compression of Material Textures (2023)
- **Source:** Vaidyanathan, Salvi, Wronski, Akenine-Möller, Ebelin, Lefohn, *Random-Access Neural Compression of Material Textures*, ACM TOG 42(4), Article 88, 2023. **checked** (author list and venue from a bibliography).
- **What it is:** neural compression of material texture sets that can be decoded at random access, so a shader can read a texel without decoding the whole texture.
- **Take:** a path to smaller material textures than block compression alone, once the material pipeline exists. Compare its quality and decode cost with BC7 and BC5 before adopting it.
- **Cost:** a decoder in the shader and a compression step at import.

## Lighting and global illumination

### Lumen (2022) and radiance caching (2021)
- **Source:** Wright, Narkowicz, Kelly, *Lumen: Real-time Global Illumination in Unreal Engine 5*, SIGGRAPH 2022 Advances course; Wright, radiance caching talk, SIGGRAPH 2021 Advances course. **checked**.
- **Take:** the surface cache and the radiance cache are the reference for real-time indirect light without baking. See `research/engines.md`.

### Real-time neural radiance caching (2021)
- **Source:** Müller, Rousselle, Novák, Keller, *Real-time Neural Radiance Caching for Path Tracing*, ACM TOG 40(4), SIGGRAPH 2021. **memory**.
- **What it is:** a small network that caches incoming radiance at path endpoints in a path tracer, so paths can stop early.
- **Take:** a way to add indirect light to a path tracer cheaply, if we ever have a ray-tracing path. Not on the reference GPU.

### ReSTIR (2020) and its successors
- **Source:** Bitterli et al., *Spatiotemporal Reservoir Resampling for Real-Time Ray Tracing with Dynamic Direct Lighting*, SIGGRAPH 2020. **memory**. Follow-ups: ReSTIR GI and ReSTIR PT (*memory*, titles to verify).
- **Take:** the many-light direct lighting method for a future ray-traced tier. Its temporal and spatial reuse is the idea to borrow for any many-light path.

### Denoising
- **Source:** Schied et al., *Spatiotemporal Variance-Guided Filtering: Real-Time Reconstruction for Path-Traced Global Illumination*, HPG 2017 (SVGF). **memory**. Vendor denoisers (NVIDIA's ReBLUR and ReLAX, and their successors) build on this line (*memory*).
- **Take:** any sampled lighting in our renderer needs a denoiser. SVGF is the starting point because it is simple and well documented.

## Geometry and GPU work

### Nanite (2021) and cluster rendering
- **Source:** Karis, Stubbe, Wihlidal, *Nanite – A Deep Dive*, SIGGRAPH 2021 Advances course. **checked**. See `research/rendering.md` section 2.
- **Take:** the cluster hierarchy and visibility buffer. We take the cluster data idea first.

### Mesh shading
- **Source:** the D3D12 Ultimate mesh shader feature and the Vulkan `VK_EXT_mesh_shader` extension (*memory*; extension name to verify on the target driver).
- **What it is:** a shader stage that generates meshlets on the GPU, replacing the vertex-index pipeline for clustered geometry.
- **Take:** cluster LOD would use mesh shaders where they exist.
- **Limit on our reference GPU:** the GTX 1050 is a Pascal part. Mesh shaders are a Turing-generation feature (*memory*, to confirm against NVIDIA's feature table). On Pascal the cluster path must use compute culling and indirect draws, which our GPU culling already does for whole objects. Mesh shaders become a path for newer GPUs, not the baseline.

### Work Graphs (D3D12, 2023 preview, 2024 release)
- **Source:** Microsoft DirectX Developer Blog: *D3D12 Work Graphs Preview* (June 2023), the release announcement (March 2024, with Agility SDK 1.613.3 and Shader Model 6.8), and *D3D12 Preview: Mesh Nodes in Work Graphs* (July 2024, Agility SDK 1.715.0). **checked**.
- **What it is:** a GPU-side scheduler. A shader can request further work (nodes) that the GPU schedules without a CPU round trip. Mesh nodes (preview) let a work graph drive the rasteriser directly.
- **Take:** the model for GPU-driven content: culling, LOD selection and material dispatch scheduled on the GPU. On Windows this is the most direct route to what our CPU-built light lists and draw batches do now.
- **Cost:** a DirectX 12 feature with its own state objects. It needs hardware and driver support that the GTX 1050 (Pascal) is unlikely to have (*memory*; check the work-graphs tier the reference GPU reports before designing around it). Our Linux path uses Vulkan, which has no direct equivalent in this form; its device-generated commands extension is the nearest analogue (*memory*, to verify). The feature is relevant to the Windows port on newer GPUs.

## Upscaling and temporal techniques

- **Temporal supersampling:** Karis, *High-Quality Temporal Supersampling*, SIGGRAPH 2014 Advances course. **memory**. The basis for TAA and temporal upscaling.
- **Vendor upscalers:** NVIDIA DLSS (neural, requires tensor cores) and AMD FSR 2 and FSR 3 (temporal, open, no tensor cores) (*memory*). FSR is the one that would run on the GTX 1050; it is worth checking its licence and integration cost before choosing.
- **Take:** dynamic resolution is in place (`weave-eye`). A temporal upscaler is the next step after it; FSR-class quality on the GTX 1050 is a measurement, not an assumption.

## Physics and simulation (research only)

- **Position-based dynamics:** Müller, Heidelberger, Hennix, Ratcliff, *Position Based Dynamics*, Journal of Visual Communication and Image Representation, 2007. **memory**. The standard for real-time cloth, soft bodies and fluids in games.
- **Extended position-based dynamics:** Macklin, Müller, Chentanez, Kim, *XPBD: Position-Based Simulation of Compliant Constrained Dynamics*, MIG 2016. **memory**. The modern form, stable at any stiffness; relevant to the custom physics engine in `areas/custom-physics-engine.md` (see the user's own plan).
- **Deterministic simulation:** see `games.md`, Factorio. Lockstep needs the same discipline in the physics as in the simulation.

## What this means for the plan

Ordered by what we would take first, given the reference GPU and the current engine:

1. Cascaded shadow maps with the PSSM split (GPU Gems 3, ch. 10), then the soft-shadow options (GPU Gems 2, ch. 17; GPU Gems 3, ch. 8).
2. Cluster data for dense geometry (Nanite's idea), with mesh shaders as a later option.
3. Neural materials as a research track only; measure a small decoder before committing.
4. Temporal upscaling for the reference GPU (FSR-class), after dynamic resolution's measurements.
5. Work graphs on the Windows path, on GPUs that report support, once the Windows build runs.
