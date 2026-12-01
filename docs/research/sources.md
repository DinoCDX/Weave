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
| 5 | Wihlidal. *Optimizing the Graphics Pipeline With Compute.* GDC 2016. | checked (title on GDC Vault); slides describe the work as AMD GCN-centric |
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

## GPU Gems (added)

| # | Source | Status |
|---|---|---|
| 43 | Pharr, Green. *Ambient Occlusion.* GPU Gems (2004), Part III, chapter 17. | checked |
| 44 | Whatley. *Toward Photorealism in Virtual Botany.* GPU Gems 2 (2005), chapter 1. | checked |
| 45 | Asirvatham, Hoppe. *Terrain Rendering Using GPU-Based Geometry Clipmaps.* GPU Gems 2, chapter 2. | checked |
| 46 | Wimmer, Bittner. *Hardware Occlusion Queries Made Useful.* GPU Gems 2, chapter 6. | checked |
| 47 | Bunnell. *Adaptive Tessellation of Subdivision Surfaces with Displacement Mapping.* GPU Gems 2, chapter 7. | checked |
| 48 | Wei. *Tile-Based Texture Mapping.* GPU Gems 2, chapter 12. | checked |
| 49 | Bunnell. *Dynamic Ambient Occlusion and Indirect Lighting.* GPU Gems 2, chapter 14. | checked |
| 50 | O'Neil. *Accurate Atmospheric Scattering.* GPU Gems 2, chapter 16. | checked (title; author memory) |
| 51 | Uralsky. *Efficient Soft-Edged Shadows Using Pixel Shader Branching.* GPU Gems 2, chapter 17. | checked |
| 52 | Lefrançois. *Implementing the mental images Phenomena Renderer on the GPU.* GPU Gems 2, chapter 13. | checked |
| 53 | Selan. *Using Lookup Tables to Accelerate Color Transformations.* GPU Gems 2, chapter 24. | checked |
| 54 | Woolley. *GPU Program Optimization.* GPU Gems 2, chapter 35. | checked |
| 55 | Lauritzen. *Summed-Area Variance Shadow Maps.* GPU Gems 3 (2007), chapter 8. | checked |
| 56 | Zhang, Sun, Nyman. *Parallel-Split Shadow Maps on Programmable GPUs.* GPU Gems 3, chapter 10. | checked |
| 57 | Lorach. *DirectX 10 Blend Shapes: Breaking the Limits.* GPU Gems 3, chapter 3. | checked |
| 58 | Diogo (surname not confirmed in the source read). *Baking Normal Maps on the GPU.* GPU Gems 3, chapter 22. | checked (title; author partly visible) |

## Recent systems and games (added)

| # | Source | Status |
|---|---|---|
| 59 | Müller, Evans, Schied, Keller. *Instant Neural Graphics Primitives with a Multiresolution Hash Encoding.* ACM TOG 41(4), SIGGRAPH 2022. | memory |
| 60 | Müller, Rousselle, Novák, Keller. *Real-time Neural Radiance Caching for Path Tracing.* ACM TOG 40(4), SIGGRAPH 2021. | memory |
| 61 | Schied et al. *Spatiotemporal Variance-Guided Filtering (SVGF).* HPG 2017. | memory |
| 62 | Karis. *High-Quality Temporal Supersampling.* SIGGRAPH 2014 Advances course. | memory |
| 63 | Müller, Heidelberger, Hennix, Ratcliff. *Position Based Dynamics.* JVCIR 2007. | memory |
| 64 | Macklin, Müller, Chentanez, Kim. *XPBD: Position-Based Simulation of Compliant Constrained Dynamics.* MIG 2016. | memory |
| 65 | Microsoft DirectX Developer Blog. *D3D12 Work Graphs Preview* (June 2023), *Work Graphs* release (March 2024), *Mesh Nodes in Work Graphs* (July 2024). | checked |
| 66 | Petri Purho. *Exploring the Tech and Design of 'Noita'.* GDC 2019, Independent Games Summit. | checked (title, speaker) |
| 67 | Tuxedo Labs, Dennis Gustafsson. GDC Twitch interview on *Teardown*. | checked (exists); content secondary |
| 68 | Teardown technical breakdown (juandiegomontoya, GitHub Pages). | secondary |
| 69 | PC Games Hardware, *Teardown im Technik-Test* (German). Technical section on shadow voxel octrees. | secondary |
| 70 | Wube Software, *Friday Facts #76 – MP inside out* (2015). | checked |
| 71 | Wube Software, *Friday Facts #188 – Bug, Bug, Desync* (2017). | checked |
| 72 | Wube Software, *Friday Facts #415 – Fix, Improve, Optimize* (2024). | checked |
| 73 | Factorio Wiki, *Desynchronization*. | checked |
| 74 | Media Molecule, *Dreams*. GDC and SIGGRAPH talks (titles unverified). | memory |
| 75 | Rockstar Games, *Red Dead Redemption 2* and RAGE (public reporting only). | memory |
| 76 | Guerrilla Games, Decima engine talks (titles unverified). | memory |
| 77 | Naughty Dog, vegetation talks for *The Last of Us Part II* (titles unverified). | memory |
| 78 | Kerbal Space Program, floating-origin technique (community and developer posts). | memory |
| 79 | Valve, *Half-Life: Alyx* physics interaction talks (titles unverified). | memory |
| 80 | Mobius Digital, *Outer Wilds* talks (titles unverified). | memory |

## Core mechanics (added)

| # | Source | Status |
|---|---|---|
| 81 | Fiedler. *Fix Your Timestep!* Gaffer On Games, *Game Physics* series. | checked (article and method) |
| 82 | Witters. *Dewitters game loop*, koonsolo.com (2012). | memory (title and date to verify) |
| 83 | Bevy engine. Physics in fixed timestep example, `RunFixedMainLoop`. | checked |
| 84 | Acton. *Data-Oriented Design and C++.* CppCon 2014. | checked (talk and slides) |
| 85 | Carruth. "Efficiency through algorithms, performance through data structures." CppCon 2014. | checked (quoted in slides) |
| 86 | Teodorescu. *Revisiting Data-Oriented Design.* Overload 30(167), 2022. | checked |
| 87 | Masmano et al. *TLSF: A New Dynamic Memory Allocator for Real-Time Systems.* ECRTS 2004. | memory |
| 88 | Wald. *On Fast Construction of SAH-based Bounding Volume Hierarchies.* IEEE RT 2007. | memory |
| 89 | Karras. *Maximizing Parallelism in the Construction of BVHs, Octrees, and k-d Trees.* HPG 2012, DOI 10.2312/EGGH/HPG12/033-037. | checked |
| 90 | Teschner et al. *Optimized Spatial Hashing for Collision Detection of Deformable Objects.* VMV 2003. | memory |
| 91 | Ulrich. *Loose Octrees.* Game Programming Gems 2, 2001. | memory |
| 92 | Naughty Dog. *Parallelizing the Naughty Dog Engine Using Fibers.* GDC 2015. | memory (title to verify) |
| 93 | O'Donnell. *FrameGraph: Extensible Rendering Architecture in Frostbite.* GDC 2017. | memory |
| 94 | Catto. *Iterative Dynamics with Temporal Coherence.* GDC 2005. | checked (GDC bibliography) |
| 95 | Catto. *Fast and Simple Physics using Sequential Impulses.* GDC 2006. | checked (PDF) |
| 96 | Catto. *Solver2D* (Box2D, 2024 post on solvers, TGS, NGS). | checked |
| 97 | Macklin et al. *Small Steps in Physics Simulation.* SCA 2019. | memory (to verify) |
| 98 | Macklin, Müller, Chentanez, Kim. *XPBD.* MIG 2016. | memory |
| 99 | Müller et al. *Position Based Dynamics.* JVCIR 2007. | memory |
| 100 | Gottschalk, Lin, Manocha. *OBBTree: A Hierarchical Structure for Rapid Interference Detection.* SIGGRAPH 1996. | memory |
| 101 | Gilbert, Johnson, Keerthi. *A Fast Procedure for Computing the Distance Between Complex Objects in Three-Dimensional Space.* IEEE J. Robotics and Automation, 1988. | memory |
| 102 | Van den Bergen. *Proximity Queries and Penetration Depth Computation on 3D Game Objects.* GDC 2001. | memory |
| 103 | Baraff. *Dynamic Simulation of Non-Penetrating Rigid Bodies.* PhD thesis, Cornell, 1992. | memory |
| 104 | Jorrit Rouwe. Jolt Physics (open source). | memory |
| 105 | Kavan et al. *Geometric Skinning with Approximate Dual Quaternion Blending.* ACM TOG 2008. | memory |
| 106 | Kovar, Gleicher, Pighin. *Motion Graphs.* SIGGRAPH 2002. | memory |
| 107 | Bollo. *Inertialization: High-Performance Animation Transitions in 'Gears of War'.* GDC 2018. | checked (reference in a published bibliography) |
| 108 | Büttner, Clavet. *Motion Matching – The Road to Next Gen Animation.* nucl.ai 2015. | checked (reference in a published paper) |
| 109 | Clavet. *Motion Matching and The Road to Next-Gen Animation.* GDC 2016. | checked |
| 110 | Holden, Kanoun, Perepichka, Popa. *Learned Motion Matching.* ACM TOG 39(4), SIGGRAPH 2020, DOI 10.1145/3386569.3392440. | checked |
| 111 | Ubisoft La Forge. Learned motion matching in *Far Cry 6* (interview). | checked |
| 112 | Holden, Komura, Saito. *Phase-Functioned Neural Networks for Character Control.* ACM TOG 36(4), SIGGRAPH 2017. | checked (through a citing paper) |
| 113 | Bergamin, Clavet, Holden, Forbes. *DReCon: Data-Driven Responsive Control of Physics-Based Characters.* ACM TOG 38(6), 2019. | checked (through a citing paper) |
| 114 | Holden. *Character Control with Neural Networks and Machine Learning.* GDC 2018. | checked (reference in a published bibliography) |
| 115 | Gleicher. *Retargetting Motion to New Characters.* SIGGRAPH 1998. | memory |
| 116 | Bernier. *Latency Compensating Methods in Client/Server In-game Protocol Design and Optimization.* GDC 2001. | checked (paper, Valve wiki copy) |
| 117 | Cannon. *Fight the Lag! The Trick Behind GGPO's Low-latency Netcode.* Game Developer Magazine, 2012. | checked (reference in a published survey) |
| 118 | Claypool and collaborators. *A Survey and Taxonomy of Latency Compensation Techniques for Network Computer Games.* ACM Computing Surveys 54(11s), 2022, DOI 10.1145/3519023. | checked |
| 119 | Valve Developer Community. *Source Multiplayer Networking.* | checked |
| 120 | Gambetta. *Client-Side Prediction and Server Reconciliation.* | memory |
| 121 | Ierusalimschy, de Figueiredo, Celes. *The Implementation of Lua.* 2005. | memory |
| 122 | Gerzon. Periphony: with-height sound reproduction. JAES, 1973. | memory |
| 123 | Microsoft. DirectStorage. | memory (API name and support to verify) |

## Shadows, voxel lighting, and scripting (added)

| # | Source | Status |
|---|---|---|
| 124 | Lauritzen, Olsson. *Virtual Shadow Maps in Fortnite Battle Royale Chapter 4.* Epic Games tech blog. | checked |
| 125 | Olsson, Billeter, Sintorn, Kämpe, Assarsson. *More Efficient Virtual Shadow Maps for Many Lights.* IEEE TVCG, 2016, DOI 10.1109/TVCG.2015.2418772. | checked (abstract and introduction) |
| 126 | Olsson, Sintorn, Kämpe, Billeter, Assarsson. *Efficient Virtual Shadow Maps for Many Lights.* I3D 2014. | checked (preview paper) |
| 127 | Crassin, Neyret, Sainz, Green, Eisemann. *Interactive Indirect Illumination Using Voxel Cone Tracing.* Computer Graphics Forum 30(7), Pacific Graphics 2011, DOI 10.1111/j.1467-8659.2011.02063.x. | checked |
| 128 | Crassin, Neyret, Lefebvre, Eisemann. *GigaVoxels: Ray-Guided Streaming for Efficient and Detailed Voxel Rendering.* I3D 2009. | checked (as a reference in 127) |
| 129 | Sugihara, Rauwendaal, Salvi. *Layered Reflective Shadow Maps for Voxel-based Indirect Illumination.* HPG 2014. | checked |
| 130 | Pterosoft studio. *VoxelGI – Real-Time Dynamic Global Illumination* (Unreal Engine 5 plugin, forum listing). | secondary (vendor claims, unverified) |
| 131 | CryEngine Sparse Voxel Octree Global Illumination (SVOGI). | memory |
| 132 | NVIDIA VXGI. | memory |
| 133 | Celes, de Figueiredo, Ierusalimschy. *Binding C/C++ Objects to Lua.* Game Programming Gems 6, 2006. | checked (book listing) |
| 134 | Ierusalimschy, de Figueiredo, Celes. *The Evolution of Lua.* HOPL III, 2007, DOI 10.1145/1238844.1238846. | checked |
| 135 | Ierusalimschy, de Figueiredo. Interview in *Masterminds of Programming* (O'Reilly, 2009), on threads and coroutines. | checked (quoted in the Lua book chapter) |
| 136 | Isla. *Handling Complexity in the Halo 2 AI.* GDC 2005. | checked |
| 137 | Isla. *Building a Better Battle: The Halo 3 AI Objectives System.* Slides (archived copy dated 2010). | checked (slide deck) |
| 138 | Orkin. *Three States and a Plan: The A.I. of F.E.A.R.* GDC 2006. | checked (slide deck) |
| 139 | Dragert et al. Layered statecharts for a behaviour-tree-scale AI (McGill). | checked (paper introduction) |
| 140 | Fikes, Nilsson. *STRIPS: A New Approach to the Application of Theorem Proving to Problem Solving.* 1971. | memory |
| 141 | Erol, Hendler, Nau. *HTN Planning: Complexity and Expressivity.* AAAI 1994. | memory |
| 142 | Mark. *Behavioral Mathematics for Game AI.* 2009. | memory |
| 143 | Harel. *Statecharts: A Visual Formalism for Complex Systems.* Science of Computer Programming, 1987. | memory |
| 144 | `rusting_engine` (Rust crate documentation): WebAssembly scripts with reflected fields and capability limits. | secondary |
| 145 | Wasm sandbox threat model (sandboxd): fuel and epoch fences, host-call accounting. | secondary |
| 146 | Plugin-host documentation (vanta-provider): no ambient authority, memory ceiling, fuel. | secondary |
| 147 | Wasmtime and Wasmi documentation (API details). | memory (to verify) |
| 148 | Bevy engine dynamic linking and hot-reload documentation. | memory |
| 149 | Rust reference: type layout and `repr(C)`. | memory |
| 150 | Unreal Engine Blueprints; Unity Visual Scripting; Godot visual tools. | memory |
| 151 | LuaJIT (Mike Pall) and JIT platform restrictions. | memory |

## Animation and C# (added)

| # | Source | Status |
|---|---|---|
| 152 | Aristidou, Lasenby. *FABRIK: A Fast, Iterative Solver for the Inverse Kinematics Problem.* Graphical Models 73(5), 2011, DOI 10.1016/j.gmod.2011.05.003. | checked |
| 153 | Aristidou, Chrysanthou, Lasenby. *Extending FABRIK with Model Constraints.* Computer Animation and Virtual Worlds, 2016. | checked (title and authors) |
| 154 | Lander. *Making Kine More Flexible.* Game Developer 5(3), 1998. | checked (cited in 152's project page) |
| 155 | Buss. *Introduction to Inverse Kinematics with Jacobian Transpose, Pseudoinverse and Damped Least Squares Methods.* 2004. | memory |
| 156 | Yin, Loken, van de Panne. *SIMBICON: Simple Biped Locomotion Control.* ACM TOG 26(3), SIGGRAPH 2007. | checked (title and year, UBC list) |
| 157 | Peng, Abbeel, Levine, van de Panne. *DeepMimic: Example-Guided Deep Reinforcement Learning of Physics-Based Character Skills.* ACM TOG 37(4), SIGGRAPH 2018, DOI 10.1145/3197517.3201311. | checked |
| 158 | Bergamin, Clavet, Holden, Forbes. *DReCon: Data-Driven Responsive Control of Physics-Based Characters.* ACM TOG 38(6), 2019. | checked (through a citing paper) |
| 159 | Kavan, Collins, Žára, O'Sullivan. *Geometric Skinning with Approximate Dual Quaternion Blending.* ACM TOG 27(4), 2008. | memory |
| 160 | Ekman, Friesen. *Facial Action Coding System.* 1978. | memory |
| 161 | Apple. ARKit face tracking blend shapes (52 coefficients). | memory |
| 162 | Brucks. *Octahedral Impostors.* 2019. | memory |
| 163 | Reynolds. *Flocks, Herds, and Schools: A Distributed Behavioral Model.* SIGGRAPH 1987. | memory |
| 164 | van den Berg, Lin, Manocha. *Reciprocal Velocity Obstacles for Real-Time Multi-Agent Navigation.* ICRA 2008. | memory |
| 165 | Frechette. Animation Compression Library (ACL), MIT licence; release notes 1.0 (2018) to 2.1 (2023). | checked |
| 166 | Epic Games. Animation Compression Library in Unreal Engine (documentation, compression levels and units). | checked |
| 167 | Epic Games. *Animation Budget Allocator in Unreal Engine* (documentation, 4.27 and current). | checked |
| 168 | Epic Games. *Overview of Mass Entity* and *Overview of Mass Gameplay* in Unreal Engine (documentation, several languages). | checked |
| 169 | Epic Games. Smart Objects and StateTree (Mass references). | checked (named in 168) |
| 170 | Community tutorial. *Designing Scalable Crowds with Mass AI* (Epic developer community). | secondary |
| 171 | Unity Technologies. MonoBehaviour and lifecycle documentation. | memory |
| 172 | Godot Engine. C# documentation (`_Ready`, `_Process`, `_PhysicsProcess`, `[Export]`). | memory |
| 173 | UnrealSharp (MIT): repository, FAQ, documentation (UE 5.3+, .NET 8 to 10, reflection-generated bindings). | checked |
| 174 | Unreal developer forums: C# support threads (no native C# in Unreal). | secondary |
| 175 | Microsoft. *Write a custom .NET host to control the .NET runtime from your native code.* Tutorial. | checked |
| 176 | Microsoft. .NET NativeAOT documentation. | memory |
| 177 | Microsoft. .NET Hot Reload documentation. | memory |
| 178 | Microsoft. `AssemblyLoadContext` documentation (collectible contexts). | memory |
| 179 | `netcorehost` (Rust crate wrapping `nethost` and `hostfxr`). | memory (name and version to verify) |

## Compiling C# and lighting (added)

| # | Source | Status |
|---|---|---|
| 180 | Unity Technologies. *Introduction to IL2CPP* (Unity 6 manual). | checked |
| 181 | Microsoft. *Native AOT deployment* and limitations (.NET documentation). | checked |
| 182 | .NET runtime repository, ILCompiler and Native AOT notes; PR discussions on the LLVM linker. | checked |
| 183 | FractalFir. `rustc_codegen_clr`: Rust compiler backend targeting .NET IL and C. | checked (README) |
| 184 | awakecoding. `rustlyn`: Rust LLVM bitcode to .NET assemblies. | checked (README) |
| 185 | `backtrip`: .NET IL decompiler and CIL disassembler in Rust (docs.rs). | checked |
| 186 | ECMA-335. Common Language Infrastructure (IL specification). | memory |
| 187 | Heitz, Dupuy, Hill, Neubelt. *Real-Time Polygonal-Light Shading with Linearly Transformed Cosines.* ACM TOG 35(4), SIGGRAPH 2016. | checked |
| 188 | Hill, Heitz. *Real-Time Area Lighting: a Journey from Research to Production.* SIGGRAPH 2016 Advances course. | checked |
| 189 | Heitz, Hill. *Linear-Light Shading* and *Real-Time Line- and Disk-Light Shading.* SIGGRAPH 2017 course and paper. | checked (course listing and blog) |
| 190 | `selfshadow/ltc_code`: reference implementation of LTC (BSD-style licence). | checked |
| 191 | Reeves, Salesin, Cook. *Rendering Antialiased Shadows with Depth Maps.* SIGGRAPH 1987. | memory |
| 192 | Fernando. *Percentage-Closer Soft Shadows.* NVIDIA whitepaper, 2005. | memory |
| 193 | Donnelly, Lauritzen. *Variance Shadow Maps.* I3D 2006. | memory |
| 194 | Annen, Mertens, Seidel, Flerackers, Kautz. *Exponential Shadow Maps.* Graphics Interface 2008. | checked (title and authors); venue memory |
| 195 | Thom (Annen). *Efficient Shadow Map Filtering.* Dissertation, Saarland, 2008. | checked (text) |
| 196 | Peters, Klein. *Moment Shadow Mapping.* I3D 2015. | checked |
| 197 | Peters, Münstermann, Wetzstein, Klein. *Beyond Hard Shadows: Moment Shadow Maps for Single Scattering, Soft Shadows and Translucent Occluders.* I3D 2016. | checked |
| 198 | Peters. *Moment-Based Methods for Real-Time Shadows and Fast Transient Imaging.* Dissertation, Bonn, 2017. | checked |
| 199 | *Neural Shadow Mapping.* arXiv 2301.05262. | checked (title and the statement on moment maps) |
| 200 | Lauritzen. *Summed-Area Variance Shadow Maps.* GPU Gems 3, chapter 8. | checked |
| 201 | Conty Estevez, Kulla. *Importance Sampling of Many Lights with Adaptive Tree Splitting.* 2018. | memory |
| 202 | Moreau et al. *Stochastic Light Culling.* 2019. | memory |
| 203 | Ramamoorthi, Hanrahan. *An Efficient Representation for Irradiance Environment Maps.* SIGGRAPH 2001. | memory |
| 204 | Hillaire. *A Scalable and Production Ready Sky and Atmosphere Rendering Technique.* EGSR 2020. | memory |
| 205 | Wronski. *Volumetric Fog.* SIGGRAPH 2014 Advances course. | memory |
| 206 | Gumin. *Wave Function Collapse.* 2016. | memory |
| 207 | Tessendorf. *Simulating Ocean Water.* SIGGRAPH 2001 course. | memory |
| 208 | McGuire, Bavoil. *Weighted Blended Order-Independent Transparency.* JCGT 2013. | memory |
| 209 | Hable. *Uncharted 2: HDR Lighting.* GDC 2010. | memory |
| 210 | Valve. *Improved Alpha-Tested Magnification for Vector Textures and Special Effects* (signed distance field text). SIGGRAPH 2007. | memory |
| 211 | Tracy (profiler), RenderDoc, PIX, Nsight. | memory |
| 212 | `cargo-fuzz` (Rust fuzzing). | memory |

## Asset import, particles, and transparency (added)

| # | Source | Status |
|---|---|---|
| 213 | ISO/IEC 12113:2022. Runtime 3D asset delivery format, Khronos glTF 2.0. | checked (standard's table of contents) |
| 214 | Khronos. *glTF 2.0 Quick Reference Guide* (Rev. 0119). | checked |
| 215 | Khronos. glTF 2.0 specification (accessors, sparse accessors, buffer views, extensions). | checked (via the reference and API documentation citing it) |
| 216 | Khronos. `KHR_texture_basisu` extension specification. | checked |
| 217 | Khronos. KTX 2.0 ratification and press release (April 2021). | checked |
| 218 | Binomial. Basis Universal (ETC1S and UASTC modes). | checked (via the Khronos release) |
| 219 | `EXT_meshopt_compression` extension and meshoptimizer (gltfpack). | checked |
| 220 | `KHR_draco_mesh_compression` extension; its limitations as stated in the meshopt discussion. | checked |
| 221 | `KHR_mesh_quantization`. | checked (named in Unity and PixiJS documentation) |
| 222 | `KHR_materials_variants`, `KHR_materials_clearcoat`, `KHR_materials_sheen`, `KHR_materials_specular`, `KHR_materials_transmission`, `KHR_materials_ior`, `KHR_materials_unlit`, `KHR_texture_transform`. | checked (names in Unity's extension enumeration) |
| 223 | `EXT_mesh_gpu_instancing`, `KHR_lights_punctual`, `EXT_structural_metadata`, `EXT_texture_webp`, `EXT_texture_avif`. | checked (names); scope of `EXT_structural_metadata` memory |
| 224 | Cantlay. *High-Speed, Off-Screen Particles.* GPU Gems 3, chapter 23 (2007). | checked |
| 225 | Jansen, Bavoil. Fast rendering of opacity-mapped particles using DirectX 11 tessellation and mixed resolutions. NVIDIA whitepaper (nearest-depth filter), 2010–2011. | checked (paper's section on nearest-depth filtering) |
| 226 | NVIDIA. Particle Upsampling Sample (GameWorks). | checked |
| 227 | Crytek. *Secrets of CryENGINE 3 Graphics Technology* (soft particles). | checked (slides, title) |
| 228 | Everitt. *Interactive Order-Independent Transparency.* NVIDIA, 2001. | checked (cited in the OIT reference list) |
| 229 | Bavoil, Myers. *Order Independent Transparency with Dual Depth Peeling.* NVIDIA, 2008. | checked (cited in the research notebook) |
| 230 | Yang, Hensley, Grün, Tatarinov. *Real-Time Concurrent Linked List Construction on the GPU.* Computer Graphics Forum, 2010. | memory |
| 231 | Enderton, Sintorn, Shirley, Luebke. *Stochastic Transparency.* IEEE TVCG 17(8), 2010, DOI 10.1109/TVCG.2010.123. | checked (cited with DOI) |
| 232 | Cesium. *Weighted Blended Order-Independent Transparency* (blog, 2014). | checked |
| 233 | NVIDIA GameWorks. Weighted Blended OIT sample. | checked |
| 234 | McGuire, Bavoil. *Weighted Blended Order-Independent Transparency.* JCGT 2(2), 2013, pp. 122–141. | checked |
| 235 | Alpha to coverage (MSAA-based transparency for foliage). Standard technique; no single source cited. | memory |
| 236 | Peters et al. *Moment-based* transparency (translucent occluders) is cited in `lighting-and-shadows.md`. | checked (see 197) |
| 237 | GPU Gems 2 chapter 19, *Generic Refraction Simulation*. | checked (CD index) |
| 238 | Wronski. *Volumetric Fog.* SIGGRAPH 2014 (cited for froxels in `lighting-and-shadows.md`). | memory |

## Remaining research (added)

| # | Source | Status |
|---|---|---|
| 239 | Asirvatham, Hoppe. *Terrain Rendering Using GPU-Based Geometry Clipmaps.* GPU Gems 2, chapter 2. | checked |
| 240 | Ulrich. *Rendering Massive Terrains Using Chunked Level of Detail Control.* SIGGRAPH 2002 course. | memory |
| 241 | Perlin. *An Image Synthesizer.* SIGGRAPH 1985. | memory |
| 242 | Mei, Decaudin, Hu. *Fast Hydraulic Erosion Simulation and Visualization on GPU.* Pacific Graphics 2007. | memory |
| 243 | Gumin. *Wave Function Collapse.* 2016. | memory |
| 244 | Tessendorf. *Simulating Ocean Water.* SIGGRAPH 2001 course. | memory |
| 245 | GPU Gems 2, chapters 12, 18, 19 (tile-based textures, water displacement, refraction). | checked (CD and chapter listing) |
| 246 | Karis. *High-Quality Temporal Supersampling.* SIGGRAPH 2014 Advances course. | checked |
| 247 | Salvi. *An Excursion in Temporal Supersampling.* GDC 2016. | checked (GDC archive) |
| 248 | Yang, Liu, Salvi. *A Survey of Temporal Antialiasing Techniques.* Computer Graphics Forum 39(2), 2020, DOI 10.1111/cgf.14018. | checked |
| 249 | Marrs, Spjut, Gruen, Sathe, McGuire. *Adaptive Temporal Antialiasing.* HPG 2018, DOI 10.1145/3231578.3231579. | checked |
| 250 | Hasselgren, Munkberg, Salvi, Patney, Lefohn. *Neural Temporal Adaptive Sampling and Denoising.* Computer Graphics Forum 39(2), 2020. | checked |
| 251 | Jimenez et al. *Dynamic Temporal Antialiasing and Upsampling in Call of Duty.* SIGGRAPH 2017 and Digital Dragons 2018. | checked (talk titles) |
| 252 | Hable. *Uncharted 2: HDR Lighting.* GDC 2010 (Naughty Dog slide deck). | checked |
| 253 | Narkowicz. ACES filmic tone mapping fit. | memory |
| 254 | Jimenez. *Next Generation Post Processing in Call of Duty: Advanced Warfare.* SIGGRAPH 2014 Advances course. | checked |
| 255 | Selan. *Using Lookup Tables to Accelerate Color Transformations.* GPU Gems 2, chapter 24. | checked |
| 256 | Muratori. *The Immediate-Mode GUI Paradigm.* 2005. | memory |
| 257 | Green. *Improved Alpha-Tested Magnification for Vector Textures and Special Effects.* SIGGRAPH 2007 (Valve). | memory |
| 258 | Unicode Standard Annexes UAX #9 (bidi), UAX #14 (line breaking). | memory |
| 259 | Unicode CLDR plural rules; ICU MessageFormat. | memory |
| 260 | Taudul. Tracy profiler. | memory |
| 261 | Baraff. *Dynamic Simulation of Non-Penetrating Rigid Bodies.* PhD thesis, 1992. | memory |
| 262 | Catto. Box2D dynamic tree (source). | memory (to read before a port) |
| 263 | Epic Games. IK Retargeter (animation documentation). | memory |
| 264 | Game Accessibility Guidelines. gameaccessibilityguidelines.com (basic, intermediate, advanced). | checked |
| 265 | Microsoft. Xbox Accessibility Guidelines and Gaming and Disability Player Experience Guide. | checked (developer resources) |
| 266 | Unity Technologies. *Accessibility basics: How to make your game more accessible.* 2026. | checked |
| 267 | AbleGamers Player Panels. | checked (named in 265) |
| 268 | Valve. GameNetworkingSockets repository (reliability, encryption, ICE, simulator). | checked |
| 269 | RFC 9000 (QUIC); RFC 8445 (ICE); RFC 8489 (STUN); RFC 8656 (TURN); RFC 8831 (WebRTC data channels). | memory |
| 270 | Hacker News discussion on QUIC for games and NAT traversal. | secondary |
| 271 | coturn (open-source TURN server). | memory |
| 272 | W3C WebGPU specification; wgpu WebGPU target. | memory |
| 273 | Mali, Adreno, PowerVR architecture guides (tile-based deferred rendering). | memory |
| 274 | `cargo-ndk`; Android NDK documentation. | memory |

## Verification round (added)

| # | Source | Status |
|---|---|---|
| 275 | Wihlidal. *Optimizing the Graphics Pipeline With Compute.* GDC 2016 (GDC Vault session). | checked (title); slides: "AMD GCN-centric" |
| 276 | Wihlidal. Talk on 4K checkerboard rendering in Battlefield 1 and Mass Effect Andromeda, GDC 2017. | checked (named in later talk material) |
| 277 | Lauritzen. *Open Problems in Real-Time Rendering*, SIGGRAPH 2017 (DICE slides). | checked (titled in slides) |
| 278 | Gleicher. *Retargetting Motion to New Characters.* Proceedings of ACM SIGGRAPH 98, pp. 33–42, DOI 10.1145/280814.280820. | checked (proceedings listing, DOI record, abstract) |
| 279 | Witters. "Game loop" article, koonsolo.com. | memory (still not located; treat as unverified) |
| 280 | Fleury. Arena allocator article. | memory (still not located) |

## Components (added)

| # | Source | Status |
|---|---|---|
| 281 | Godot `scene/main/node.h`, `node.cpp`: `add_to_group`, `is_in_group`, `get_groups`, persistent flag. | checked |
| 282 | Godot `scene/main/scene_tree.cpp`: group index, `get_nodes_in_group`, `call_group_flagsp`. | checked |
| 283 | Godot `scene/gui/control.h`, `control.cpp`: anchors, `LayoutPreset`, size flags, focus modes. | checked |
| 284 | Godot `scene/gui/box_container.cpp` and `.h`: `BoxContainer`, `HBoxContainer`, `VBoxContainer`. | checked |
| 285 | Godot `scene/gui/base_button.cpp`: `pressed`, `button_up`, `button_down`, `toggled`. | checked |
| 286 | Godot `scene/gui/line_edit.cpp`: `text_changed`, `text_change_rejected`, `text_submitted`, `editing_toggled`. | checked |
| 287 | Godot `scene/gui/range.h`, `range.cpp`: `Range` base, `value_changed`, `changed`. | checked |
| 288 | Godot `scene/resources/packed_scene.h`: `PackedScene::instantiate`. | checked |
| 289 | Unity Technologies. Prefabs, prefab overrides, nested prefabs, prefab variants (manual). | memory |
| 290 | Unity Technologies. Tags, layers, `GameObject.FindWithTag`. | memory |
| 291 | Epic Games. Actor tags and `ActorHasTag` / `GetAllActorsWithTag` (documentation). | memory |
