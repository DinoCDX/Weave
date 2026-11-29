# Innovative games and what to take

Games whose technical choices are worth studying for WeaveEngineX. Each entry names the source of the technical claim and its strength. The strongest sources are developer talks and posts. Press and third-party analyses are labelled *secondary*. Claims from memory are labelled *memory*.

We take the idea, the trade-off, or the measurement method. We do not copy assets, shaders, or code from any game.

## Noita (Nolla Games, 2019)

- **Source:** Petri Purho, *Exploring the Tech and Design of 'Noita'*, GDC 2019, Independent Games Summit (**checked**: session title, speaker, company). The talk covers scaling a falling-sand simulation to large continuous worlds, and integrating destructible rigid-body physics. Developer interviews (Gamasutra, Rock Paper Shotgun, a Nolla AMA; **checked** as titles).
- **What it does:** every pixel is a material with its own state, simulated each frame. The world is split into chunks that are updated only when dirty. Rigid bodies made of pixels are integrated with a conventional physics engine (Box2D is the library developers have discussed; *secondary*).
- **Take:**
  - **Chunked dirty simulation.** Only chunks that changed are updated. This is the same idea as our revision counter, applied to simulation state. Our `ObjectWorld::revision` already tracks change; a chunk-level revision would do the same job for voxel or pixel state.
  - **Two representations of one object.** A rigid body that breaks into pixels and back. Our scene format would need a way to store a destructible object as both.
- **Leave:** the pixel-by-pixel cellular automaton as the main world representation. It does not scale to our target scenes without a much larger budget.
- **Measure first:** the cost of a dirty-chunk pass on the GTX 1050 and the CPU, at the chunk sizes the talk discusses.

## Teardown (Tuxedo Labs, 2022)

- **Sources:** Tuxedo Labs' own statements in the GDC Twitch interview with Dennis Gustafsson (*checked*: interview exists, speaker). Developer interview at 80.lv on voxel volumes and multiplayer (*checked*: exists; content *secondary*). Third-party technical breakdown (juandiegomontoya, *secondary*), and a German hardware review with a technical section (PC Games Hardware, *secondary*).
- **What it does, per the secondary analyses:** a deferred renderer on OpenGL 3.3. Each object is a voxel volume. The renderer rasterises each object's oriented bounding box and traces rays through the voxel volume in the fragment shader using a DDA traversal accelerated by mipmapped occupancy. Lighting is dynamic, with shadow information stored in a separate voxel structure (an octree of shadow bits, per the PC Games Hardware analysis). Levels are stored with run-length encoding. Transparency uses dithering. The developers describe the whole engine as built on voxel volumes, with no triangles.
- **Take:**
  - **Rasterise the bounding box, trace inside.** An efficient way to get per-object ray-traced detail without a BVH per object. Compare it with our per-vertex bake and with a future voxel object type.
  - **One representation, derived accelerators.** Physics and shadow structures derived from the render volume at run time instead of stored. This suits our format: store one thing, derive the rest.
  - **Run-length encoding for sparse volumes** on disk. Cheap, fast to load; the same format pressure as our `.wobj`.
- **Leave:** an all-voxel engine. Our renderer is triangle-based and that is a deliberate choice for the materials and glTF path.
- **Measure first:** the DDA traversal cost per pixel against a triangle rasteriser for the same object.

## Factorio (Wube Software, 2013 onwards)

- **Sources:** the developer's own *Friday Facts* posts. #76, *MP inside out* (2015), describes the lockstep architecture (**checked**). #188, *Bug, Bug, Desync* (2017), describes desync reports and their cause (**checked**). #415, *Fix, Improve, Optimize* (2024), describes deterministic multithreading as hard (**checked**). The official wiki's desync page (**checked**).
- **What it does:** deterministic lockstep. Each peer runs the same simulation, and only player inputs cross the network. A desync is a difference in the simulated state, detected and reported.
- **Take:**
  - **Determinism as a design rule.** Our heart is deterministic per frame today. Any future parallel system, and any multiplayer, must keep that. The desync-report idea (dump the state when peers disagree) is cheap to build and is the only way to find nondeterminism in practice.
  - **Input-only networking.** Keep the simulation's inputs as the thing that is recorded and replayed. This also gives us replays and deterministic tests for free.
- **Leave:** nothing in the simulation model; it fits our object world well.
- **Measure first:** the cost of a full state hash per frame on a scene of 100,000 objects (the scale Factorio reaches). A hash is a precondition for a desync report.

## Ghost of Tsushima (Sucker Punch, 2020)

Covered in detail in `engines.md` and `rendering.md` section 8 (checked GDC 2021 talks on grass, wind and landscape). Take: per-blade GPU generation within a chunk, view-space blade stretching, height-based bending, and the far-distance replacement (to verify).

## Dreams (Media Molecule, 2020)

- **Source:** *memory*. Developer talks at GDC and SIGGRAPH describe a user-creation game built on signed distance fields and a blend of procedural and sculpted content. The exact talk titles and years are unverified.
- **Take:** signed-distance-field modelling as an authoring format, with conversion to a triangle mesh for rendering. A future procedural asset type could use SDFs. Verify before design.

## Red Dead Redemption 2 (Rockstar, 2018) and RAGE

- **Source:** *memory*, with public reporting only. Rockstar has not published its engine internals.
- **What is commonly reported:** dense vegetation, wind, detailed weather and wet surfaces, and character animation that blends procedural and keyframed motion.
- **Take:** the general problem of blending a large detailed open world with streaming. The published techniques for this are cell-based streaming and distance-based LOD (general references). Do not treat anything here as a Rockstar design.

## Horizon Forbidden West (Guerrilla Games, 2022) and the Decima engine

- **Source:** *memory*. Guerrilla's talks on the Decima engine (GDC and SIGGRAPH, mid-2010s onward) describe GPU-driven culling and a streaming, data-driven world. Titles unverified.
- **Take:** the general approach of a GPU-driven culling pass with a compact per-instance data layout, which we already have in part (`weave-eye` GPU culling, compact 64-byte instance record). Compare our culling rate with a published figure when one is verified.

## The Last of Us Part II (Naughty Dog, 2020)

- **Source:** *memory*. Naughty Dog's GDC talks on the grass and vegetation of the game describe layered grass and foliage placement and a wind system. Titles unverified.
- **Take:** the same vegetation problem as Ghost of Tsushima, approached with artist-placed foliage and runtime grass. Useful as a second opinion on the grass design.

## Breath of the Wild (Nintendo, 2017)

- **Source:** *memory*. Public talks have discussed the physics-based chemistry system and the open-world simulation. Specifics unverified.
- **Take:** a rule-based simulation of interacting materials (fire, wet, electricity) as gameplay. This is a design reference for any destructible or material-interaction system. It needs no special rendering.

## Kerbal Space Program (Squad, 2015)

- **Source:** *memory*. The game is known for its rigid-body physics on vehicles built from parts, with a "floating origin" that shifts the world around the player to keep numbers small.
- **Take:** the floating origin is a small, well-known technique for large worlds with single-precision floats. We need it if the world goes beyond a few kilometres. Note it in the scene format's coordinate rules before it is needed.

## Minecraft (Mojang, 2011)

- **Source:** *memory*. Chunk streaming and the chunk-based world data are widely documented by the community.
- **Take:** fixed-size chunks with independent load, save and mesh rebuild. Our scene format is per-object; a chunked terrain would need its own file layout. Not a priority.

## Half-Life: Alyx (Valve, 2020)

- **Source:** *memory*. Valve's physics and interaction work is documented in public talks and interviews. Specifics unverified.
- **Take:** physics-driven interaction as the main verb (grab, throw, stack). A reference for how a physics engine is exposed to scripts and to the player.

## Outer Wilds (Mobius Digital, 2019)

- **Source:** *memory*. Developer talks describe the procedurally placed, orbiting bodies and the time-loop state.
- **Take:** a world whose state is fully determined by time and a seed. This is the deterministic-state idea from Factorio applied to a whole world. It fits a seeded procedural pipeline.

## What we take, in order

1. **Dirty-chunk simulation** (Noita). Needed for any destructible or simulated material world.
2. **Determinism and a state hash** (Factorio). Needed before any parallel system or multiplayer. Cheap to start.
3. **Bounding-box ray tracing and derived accelerators** (Teardown). A research item for object-level detail and for shadows on voxel-like objects.
4. **Floating origin** (Kerbal Space Program). Needed before worlds get large; cheap to add to the coordinate rules now.
5. **Vegetation and wind** (Ghost of Tsushima, Last of Us Part II). Already the phase-level plan; these are the second and third opinions on it.
6. **Procedural SDF assets** (Dreams). A research item for a future asset type.
