# Engine research

What the large engines do, what is public, what we take, and what we leave. Each source is marked **checked** (confirmed against the source by search or by reading the file) or **memory** (written from knowledge and not yet confirmed). Nothing here is copied from proprietary material.

## Godot Engine (MIT) — the editor base

Checked: the editor sources (paths below), the undo API, and the clustered forward renderer.

- **Editor docks:** `editor/docks/scene_tree_dock.cpp` (scene tree), `editor/docks/inspector_dock.cpp` (inspector), `editor/docks/filesystem_dock.cpp` (file system).
- **Inspector property widgets:** `editor/inspector/editor_properties.cpp`, `editor/inspector/editor_inspector.cpp`.
- **Script editor:** `editor/script/script_editor_plugin.cpp` and `.h`; the text control is `scene/gui/code_edit.h`.
- **Undo and redo:** `core/object/undo_redo.h` and `.cpp`. Edits are grouped with `create_action(name, merge_mode)` and `commit_action()`. Merge modes are `MERGE_DISABLE`, `MERGE_ENDS` and `MERGE_ALL`.
- **Renderers:** Forward+, Mobile and Compatibility. The Forward+ path is clustered shading, the same family as our renderer: `servers/rendering/renderer_rd/forward_clustered/render_forward_clustered.cpp`.
- **Theme:** `editor/themes/editor_theme_manager.cpp`. The default dark preset has base colour 0.161, accent (0.337, 0.62, 1.0) and contrast 0.3. Checked.

We take: the editor, its undo transactions and merge modes, the theme, and the dock layout. We study Godot's global illumination options (SDFGI, VoxelGI) and leave them for later, since they need a distance-field bake we do not have.

## Unity (commercial)

- **Scriptable Render Pipelines (URP, HDRP):** render passes configured in code. Our render graph (`weave-eye/src/graph.rs`) follows the same idea. *Memory.*
- **DOTS / ECS with Burst-compiled jobs:** data-oriented entities and components. Our `weave-heart` stores components in an archetype world (hecs). *Memory.*
- **Light probes and Adaptive Probe Volumes:** irradiance as spherical harmonics, placed by an automatic sampler. See `rendering.md` section 5. *Memory.*
- **GPU instancing:** repeated meshes drawn from a per-instance buffer. Implemented here. *Memory.*
- **Shader Graph:** node-based shader authoring. Not planned yet; materials are parameter-based first.

We take: the render pass structure (done) and probes (planned). We leave the job system until profiling asks for it.

## Unreal Engine (commercial)

- **Nanite.** Checked: Brian Karis, Rune Stubbe and Graham Wihlidal, *Nanite – A Deep Dive*, SIGGRAPH 2021, Advances in Real-Time Rendering in Games course (the course lists it as "A Deep Dive into Nanite Virtualized Geometry"). The publicly described core is a cluster hierarchy, streaming by cluster, and a visibility buffer, with software rasterisation for small triangles. Karis's course paper is about 155 pages. We take the cluster-based LOD idea (plan item 3) and the visibility-buffer idea as a later option. We do not take Nanite as a whole.
- **Lumen.** Checked: Daniel Wright, Krzysztof Narkowicz and Patrick Kelly, *Lumen: Real-time Global Illumination in Unreal Engine 5*, SIGGRAPH 2022, Advances in Real-Time Rendering in Games course. The talk describes a surface cache, screen-space tracing, software ray tracing against a global signed distance field (which gives a binary hit or miss), and hardware ray tracing where available. Indirect diffuse is computed with a final gather based on radiance caching. Daniel Wright's radiance caching talk was at SIGGRAPH 2021 (Advances course, checked). Lumen's published design is the best public reference for real-time GI without baking, and the one to measure any probe system against.
- **Virtual shadow maps.** Epic documentation. *Memory.*
- **Slate and UMG** (UI) and **Blueprints** (visual scripting). Not relevant to us.

We take: the surface cache idea and radiance caching as a later GI option. We leave Lumen and Nanite as wholes.

## Rockstar RAGE (proprietary)

Public information is limited. What is commonly reported, and cannot be checked against Rockstar's own documents:

- RAGE is used in the Grand Theft Auto and Red Dead Redemption series. *Memory, widely reported.*
- Euphoria, the procedural animation system from NaturalMotion, was used in earlier titles of that series. Public descriptions say it blends physics-based responses into keyframed animation. *Memory, widely reported.*

We do not copy anything from RAGE. Our research target from this family is the general problem: large open worlds with streaming, and character motion blended with physics. The relevant public techniques are cell-based streaming and distance-based LOD for large worlds, and blend-tree controllers for characters. These are covered in general references, not in RAGE documents.

## Ghost of Tsushima (Sucker Punch, proprietary)

Public material is conference talks and developer posts. Checked: the talk titles and speakers. Where a detail comes from a community post rather than the talk, it is marked.

- **Eric Wohllaib, *Procedural Grass in 'Ghost of Tsushima'*, GDC 2021, Advanced Graphics Summit (checked).** The grass is generated per blade on the GPU, with its own procedural appearance and animation, so that acres of grass fit in memory and performance limits. Blades are stretched in view space when they face the camera, and bent by their height. The stretching is described in a public reimplementation (2Retr0/GodotGrass on GitHub, which cites the talk; checked).
- **Bill Rockenbeck, *Blowing from the West: Simulating Wind in 'Ghost of Tsushima'*, GDC 2021 (checked).** Wind simulation and its use in gameplay (the Guiding Wind). The talk covers how systems combine to simulate wind-driven motion.
- **Matthew Pohlmann, *Samurai Landscapes: Building and Rendering Tsushima Island on PS4*, GDC 2021 (checked).** The island's landscape pipeline and the runtime systems that manage the data within budget.
- **Jasmin Patry, *Real-Time Samurai Cinema: Lighting, Atmosphere, and Tone Mapping in Ghost of Tsushima*, SIGGRAPH 2021 Advances course (checked).**
- **Far-distance foliage.** A developer thread (community summary, not the talk; marked) reports that distant foliage is removed and replaced with an artist-authored texture. Verify against the talk before relying on it.
- **Grass cost.** A third-party write-up reports about 83,000 blades on screen in about 2.5 ms (marked: secondary source, unverified).
- **Ghost of Yōtei** (2025): Sucker Punch's engineering talk, as summarised by press, describes moving instance management to the GPU and culling before the G-buffer (marked: secondary source).

We take: per-blade GPU generation within a chunk, view-space blade stretching, height-based bending, and the far-distance replacement with texture (verify first). We build these in the open, from published general techniques, and do not reproduce their shaders.

## Other reference points

- **Bevy (MIT/Apache, Rust):** an ECS and renderer in Rust. A comparison point for `weave-heart`. *Memory.*
- **Fyrox and Amethyst (Rust):** Rust game engines. Useful for what not to do with scene formats. *Memory.*
- **glTF 2.0 (Khronos):** our import format for materials. See `materials.md`. *Memory.*
- **OpenUSD (Pixar):** scene composition with layers and references. Relevant to our overrides design. Not planned. *Memory.*
