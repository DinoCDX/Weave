# Data layout, memory, and parallel structure

## Data-oriented design

Mike Acton, *Data-Oriented Design and C++*, CppCon 2014 (**checked**: talk and slides, Insomniac Games). The central claims: the transformation of data is what a program does, so design from the data outward; and the cost of a program is dominated by memory access, so cache lines decide the speed. Chandler Carruth's line from the same conference, "efficiency through algorithms, performance through data structures" (**checked**, quoted in the slides). Radu Teodorescu, *Revisiting Data-Oriented Design*, Overload 30(167), 2022 (**checked**), reviews the principles and when they apply beyond performance code.

A cache line is typically 64 bytes (Acton's slides, **checked**). Iterating a struct array that carries unused fields wastes most of each line. Structure-of-arrays (SoA) keeps one field's values contiguous.

```rust
// Array of structs: each Transform drags 40 bytes through the cache to read 12.
struct Transform { position: [f32; 3], rotation: [f32; 4], scale: [f32; 3] }
let positions: Vec<Transform>;

// Structure of arrays: a loop over positions touches only position data.
struct Transforms { position: Vec<[f32; 3]>, rotation: Vec<[f32; 4]>, scale: Vec<[f32; 3]> }
```

## Archetype storage (ECS)

An entity-component-system stores each combination of components as an archetype: a table where each component is a column, so a query over a set of components iterates dense columns. Our `weave-heart` stores components in an archetype world through `hecs` (pinned; see `decisions.md` D-04). Entity identity is kept separate from storage, which is what lets us keep stable object IDs across reloads and undo.

The cost to know: adding or removing a component moves an entity to another archetype, so churn (frequent component changes) is expensive. The benchmark in `benchmarks.md` (C-001) measures per-object tick cost; a churn benchmark does not exist yet and should be added before scripts make churn common.

## Allocators

- **Arena (bump) allocator.** Allocate by advancing a pointer, free everything at once. Right for per-frame and per-tick scratch data. Ryan Fleury's *Untangling Lifetimes: The Arena Allocator* (*memory*, title to verify) and the allocator series in the gamedev.net article referenced in `sources.md` describe the pattern.
- **Pool allocator.** Fixed-size slots, free list. Right for many objects of one type (particles, bullets).
- **TLSF (two-level segregated fit).** Masmano et al., *TLSF: A New Dynamic Memory Allocator for Real-Time Systems*, ECRTS 2004 (*memory*). O(1) allocation with bounded fragmentation; the usual general-purpose real-time choice.

Rule for us: no allocation inside the simulation tick except from an arena or a pool owned by the world.

## Spatial structures

- **Bounding volume hierarchy (BVH).** Used for ray queries and broad-phase collision. Quality is set by how it is built. The surface-area heuristic (SAH) gives high-quality trees for ray tracing (Ingo Wald, *On Fast Construction of SAH-based Bounding Volume Hierarchies*, IEEE RT 2007; *memory*).
- **Parallel construction from Morton codes.** Tero Karras, *Maximizing Parallelism in the Construction of BVHs, Octrees, and k-d Trees*, Eurographics/ACM HPG 2012, DOI 10.2312/EGGH/HPG12/033-037 (**checked**). Assign each primitive a Morton code (interleave the bits of its quantised centroid), sort, then build the radix tree in parallel. The tree is built in one pass with no level-by-level sequence.

```rust
// Morton code for a point in the unit cube, 10 bits per axis (sketch after Karras 2012).
fn spread_bits(mut v: u32) -> u32 {
    v = (v | (v << 16)) & 0x0300FF;
    v = (v | (v << 8)) & 0x0300F00F;
    v = (v | (v << 4)) & 0x030C30C3;
    v = (v | (v << 2)) & 0x09249249;
    v
}
fn morton3(x: f32, y: f32, z: f32) -> u32 {
    let q = |c: f32| (c.clamp(0.0, 1.0) * 1023.0) as u32;
    spread_bits(q(x)) | (spread_bits(q(y)) << 1) | (spread_bits(q(z)) << 2)
}
```

- **Uniform grid and spatial hashing.** Teschner et al., *Optimized Spatial Hashing for Collision Detection of Deformable Objects*, VMV 2003 (*memory*). Constant-time neighbour queries when object sizes are similar.
- **Loose octree.** Thatcher Ulrich, *Loose Octrees*, in *Game Programming Gems* 2, 2001 (*memory*). Objects sit in a node that fits their bounds, so they do not straddle split planes.

## Job systems and task graphs

- **Work-stealing job system.** Each worker has a deque; idle workers steal. The model behind most modern engine job systems.
- **Fibers.** Naughty Dog's *Parallelizing the Naughty Dog Engine Using Fibers*, GDC 2015 (Gyrling; *memory*, title to verify). Lightweight tasks that can block without blocking the thread.
- **Frame graph.** Yuriy O'Donnell, *FrameGraph: Extensible Rendering Architecture in Frostbite*, GDC 2017 (*memory*). Passes declare their resource reads and writes; the graph schedules, culls unused passes, and allocates transient resources. Our render graph (`weave-eye/src/graph.rs`) does the first and third parts.

Determinism constraint: parallel systems that write shared state need a fixed merge order (Factorio, `networking.md`). Factorio's developers report that deterministic multithreading is hard and caught a desync only by simulating fewer CPU cores (*Friday Facts #415*, **checked**).

## Where we stand

- SoA-style data: the renderer's instance buffers are compact (64-byte instance record). The heart uses archetypes.
- Arena or pool allocation for the tick: not verified. Check `weave-heart` before claiming it.
- Spatial structures: BVH for the bake (`weave-eye/src/bake.rs`, four-triangle leaves); not parallel-built (the bake is one-off).
- Job system: none. Systems run in order on one thread.

## What we take

1. Rule: no allocation in the tick except from a world-owned arena or pool.
2. A churn benchmark (add and remove components per tick) before scripts can cause it.
3. Parallel Morton-code BVH build for any runtime BVH (broad phase, dynamic objects), not for the one-off bake.
4. A work-stealing job system only after a measured serial bottleneck, with the merge-order rule above.
