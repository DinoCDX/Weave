# Crowds and level of detail

A crowd is many characters with simple behaviour: moving through a street, standing in a stadium, a battle line. The problem is cost per character, which must fall with distance and with the number of characters on screen, and a crowd's animation must not cost more than the main character's.

## Unreal Engine: Mass

Mass Entity is Unreal's data-oriented framework for large numbers of entities (**checked**: Epic's documentation, *Overview of Mass Entity in Unreal Engine* and *Overview of Mass Gameplay*). Its parts, as the documentation names them:

- **Mass Entity** itself: entities are data, with traits; templates come from `MassEntityConfig` assets, with inheritance.
- **Mass Spawner** and **Mass Entity Definition** assets: which actor types spawn, and where (a distribution generator).
- **Mass LOD**: calculates a level of detail for each entity, in four levels (high, medium, low, off), with a distance and a maximum count per level, and a floating-point LOD weight from 0.0 (high) to 3.0 (off) (**checked**, the Simplified Chinese version of the documentation, which gives these values).
- **Mass (Representation/Visualization) LOD**: chooses how each entity is shown. The four representations are a high-resolution actor, a low-resolution actor, an instanced static mesh (ISM), and nothing (**checked**, same source). The same documentation describes the instanced static mesh as the cheapest way to display an actor, and says that its animation (vertex animation) is experimental in the version documented.
- **Mass Simulation LOD**: groups entities by LOD for their processing, with a variable update frequency for the calculations (**checked**).
- **Mass Replication LOD**: calculates a relevance LOD per connected client, to limit bandwidth (**checked**).
- **Mass StateTree** and **Mass Signals**: entity behaviour with StateTree, and named signals woken on demand, a payload-free event (**checked**).

The lesson for us is the layering: entities are data, and each concern (representation, simulation, replication) has its own LOD, computed from the same per-entity significance.

## The Animation Budget Allocator

A plugin that limits the CPU time spent on skeletal mesh animation per frame (**checked**: Epic's documentation). Mechanics, as documented:

- A budget in milliseconds of game-thread work, set per platform.
- Each skeletal mesh component's tick rate is throttled to fit the budget. The nearest, most important meshes keep the highest rate; distant ones drop frame rate and quality first.
- Two behaviours for throttled meshes: update at a lower rate, and optionally interpolate between updates (**checked**).
- The component class `SkeletalMeshComponentBudgeted` opts a mesh in (**checked**, the Japanese documentation).
- A console variable controls how fast "always ticked" components fall off under load: a range of 0.1 to 0.9, default 0.8 (**checked**, the 4.27 documentation).
- A debug overlay and statistics overlay show what the allocator is doing (**checked**).

The lesson: animation has a time budget that the engine enforces, and the enforcement is by significance (distance, visibility, importance), with graceful degradation.

## Crowd simulation

**Flocking.** Craig Reynolds, *Flocks, Herds, and Schools: A Distributed Behavioral Model*, SIGGRAPH 1987 (*memory*): three rules (separation, alignment, cohesion) produce flocking. The base of most crowd behaviour.

**Reciprocal velocity obstacles.** Jur van den Berg, Ming Lin, Dinesh Manocha, *Reciprocal Velocity Obstacles for Real-Time Multi-Agent Navigation*, ICRA 2008 (*memory*). Each agent avoids others assuming they avoid it too; the standard local avoidance method in games.

**Crowd navigation.** Navigation meshes and flow fields (*memory*) give paths for many agents without per-agent search.

**Smart objects and behaviour.** Unreal's Smart Objects and StateTree drive crowd actions (sit, wait, talk) (**checked**: the Mass StateTree and Smart Objects references in the Mass documentation set).

## Representation LOD in practice

| Representation | Per-character cost | Quality | Use |
|---|---|---|---|
| Full skeletal mesh with full animation | highest | highest | closest 5 to 10 characters |
| Skeletal mesh, reduced bones, lower update rate | medium | medium | next band |
| Vertex animation texture on an instanced mesh | low (GPU) | fixed clips | distant crowds |
| Impostor (billboard snapshot of the animated character) | lowest | view-dependent | the far crowd |
| Nothing | zero | none | off-screen or far |

Transitions between representations must hide pops: dithered transitions or a short crossfade (*memory*; Unreal's LOD dithering and Unity's LOD cross-fade are the common forms).

## Impostors

A set of pre-rendered views of a character, from many angles and frames, selected by the view direction at run time. Octahedral impostors (Ryan Brucks, *Octahedral Impostors*, 2019; *memory*) store the views in a single texture with a mapping that covers the sphere of directions. Cheap and effective at distance; the artifacts appear at close range and at grazing angles.

## Costs and budgets

For a crowd of 10,000 agents on the reference hardware, the budget structure is:

- Simulation: flocking and avoidance per agent, over spatial cells (`data-and-memory.md`). Cost grows with neighbours; cell size and update frequency are the knobs.
- Animation: the allocator's budget, shared across the visible crowd.
- Rendering: instanced draws per representation band, with GPU culling (`weave-eye` already culls instances on the GPU, which is the right base).

None of these numbers are measured for WeaveEngineX. The first crowd benchmark needs the skinned path first.

## Where we stand

No crowd, no LOD representation other than cube instances, no animation budget. The renderer's GPU culling, instance records, and discrete LOD (`docs/decisions.md`, D-R1 to D-R15) are the base: they already do the representation switch for static meshes.

## What we take

1. Entities as data with per-concern LOD (Mass's layering). Our heart already stores components per object; a crowd is a query over a component set.
2. An animation budget with significance-based throttling (the Allocator's idea) before the first crowd, measured against a frame budget per character class.
3. Four representations: skeletal, reduced skeletal, VAT instances, impostors, with a crossfade or dither between bands.
4. Local avoidance (RVO) and flow-field navigation for crowd movement, after the navigation layer exists.
5. Benchmarks at 100, 1,000 and 10,000 agents with the representation mix recorded, on the reference hardware.
