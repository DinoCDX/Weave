# Sources

Every citation used in `research/`. **Status**:

- **checked**: confirmed by web search of the publisher, bibliography, or the source file.
- **memory**: written from knowledge and not yet confirmed. Check before citing in a decision.
- **community** or **secondary**: from a developer thread, press, or third-party write-up. Not evidence on its own.

## Rendering and lighting

| # | Source | Status |
|---|---|---|
| 1 | Olsson, Billeter, Assarsson. *Clustered Deferred and Forward Shading.* HPG 2012. | memory |
| 2 | Harada, McKee, Yang. *Forward+: Bringing Deferred Lighting to the Next Level.* Eurographics 2012 (short paper). | memory |
| 3 | Greene, Kass, Miller. *Hierarchical Z-Buffer Visibility.* SIGGRAPH 1993. | memory |
| 4 | Haar, Aaltonen. *GPU-driven rendering pipelines.* SIGGRAPH 2015 Advances in Real-Time Rendering course. | checked (author and venue, from a bibliography) |
| 5 | Wihlidal. *Optimizing the Graphics Pipeline with Compute.* GDC 2016. | memory (title to verify) |
| 6 | Karis, Stubbe, Wihlidal. *Nanite – A Deep Dive.* SIGGRAPH 2021 Advances in Real-Time Rendering in Games course. | checked |
| 7 | Engel. *Cascaded Shadow Maps.* ShaderX5, 2006. | memory |
| 8 | Zhang, Fernando, Liu. *Parallel-Split Shadow Maps for Large-Scale Virtual Environments.* VRST 2006. | memory |
| 9 | Fernando. *Percentage-Closer Soft Shadows.* NVIDIA whitepaper, 2005. | memory |
| 10 | Donnelly, Lauritzen. *Variance Shadow Maps.* I3D 2006. | memory |
| 11 | Bavoil, Sainz. *Screen Space Ambient Occlusion.* NVIDIA developer article, 2008. | memory |
| 12 | Bavoil, Sainz, Dimitrov. *Image-Space Horizon-Based Ambient Occlusion.* SIGGRAPH 2008 talk. | memory |
| 13 | Jimenez et al. *Practical Realtime Strategies for Accurate Indirect Occlusion.* SIGGRAPH 2016 course. | memory |
| 14 | Ramamoorthi, Hanrahan. *An Efficient Representation for Irradiance Environment Maps.* SIGGRAPH 2001. | memory |
| 15 | Majercik, Guertin, Nowrouzezahrai, McGuire. *Dynamic Diffuse Global Illumination with Ray-Traced Irradiance Fields.* JCGT 2019. | memory |
| 16 | Bitterli et al. *Spatiotemporal Reservoir Resampling for Real-Time Ray Tracing with Dynamic Direct Lighting.* SIGGRAPH 2020. | memory |
| 17 | Karis. *Real Shading in Unreal Engine 4.* SIGGRAPH 2013 course. | memory |
| 18 | Jimenez. *Next Generation Post Processing in Call of Duty: Advanced Warfare.* SIGGRAPH 2014. | memory |
| 19 | Wright, Narkowicz, Kelly. *Lumen: Real-time Global Illumination in Unreal Engine 5.* SIGGRAPH 2022 Advances course. | checked |
| 20 | Wright. Radiance caching talk, SIGGRAPH 2021 Advances course. | checked (title and course) |
| 21 | Mittring, Dudash. *Advanced Virtual Texture Topics.* SIGGRAPH 2008 course. | memory |

## Materials

| # | Source | Status |
|---|---|---|
| 22 | Walter, Marschner, Li, Torrance. *Microfacet Models for Refraction through Rough Surfaces.* EGSR 2007. | memory |
| 23 | Smith. *Geometrical Shadowing of a Random Rough Surface.* IEEE Transactions on Antennas and Propagation, 1967. | memory |
| 24 | Schlick. *An Inexpensive BRDF Model for Physically-Based Rendering.* Computer Graphics Forum, 1994. | memory |
| 25 | Burley. *Physically Based Shading at Disney.* SIGGRAPH 2012 course. | memory |
| 26 | Heitz. *Understanding the Masking-Shadowing Function in Microfacet-Based BRDFs.* JCGT 2014. | memory |
| 27 | Khronos Group. *glTF 2.0 Specification*, materials section. | memory |

## Vegetation and foliage

| # | Source | Status |
|---|---|---|
| 28 | Pelzer. *Rendering Countless Blades of Waving Grass.* GPU Gems (2004), Part I, chapter 7. | checked |
| 29 | GPU Gems 2, chapter 1, *Toward Photorealism in Virtual Botany*, which builds on Pelzer. | checked |
| 30 | Wohllaib. *Procedural Grass in 'Ghost of Tsushima'.* GDC 2021, Advanced Graphics Summit. | checked (title, speaker, session) |
| 31 | Rockenbeck. *Blowing from the West: Simulating Wind in 'Ghost of Tsushima'.* GDC 2021. | checked (title, speaker) |
| 32 | Pohlmann. *Samurai Landscapes: Building and Rendering Tsushima Island on PS4.* GDC 2021. | checked (title, speaker) |
| 33 | Patry. *Real-Time Samurai Cinema: Lighting, Atmosphere, and Tone Mapping in Ghost of Tsushima.* SIGGRAPH 2021 Advances course. | checked |
| 34 | 2Retr0, GodotGrass (GitHub). A reimplementation that cites the Wohllaib talk for view-space blade stretching. | checked (repository text) |
| 35 | Far-distance foliage replaced by an authored texture (Ghost of Tsushima). | community (developer thread; verify against talk 30) |
| 36 | About 83,000 blades on screen in about 2.5 ms (Ghost of Tsushima). | secondary (third-party write-up, unverified) |
| 37 | Ghost of Yōtei engineering talk, GPU instance management and culling before the G-buffer. | secondary (press summary) |

## Engines and tools

| # | Source | Status |
|---|---|---|
| 38 | Godot Engine source, MIT licence. https://github.com/godotengine/godot. Files named in `editor.md` and `engines.md`. | checked |
| 39 | Godot undo API: `core/object/undo_redo.h`. | checked |
| 40 | Godot clustered forward renderer: `servers/rendering/renderer_rd/forward_clustered/render_forward_clustered.cpp`. | checked |
| 41 | Godot theme defaults: `editor/themes/editor_theme_manager.cpp`. | checked |
| 42 | Euphoria (NaturalMotion) and RAGE (Rockstar). Public reporting only. | community (not verifiable from proprietary sources) |
