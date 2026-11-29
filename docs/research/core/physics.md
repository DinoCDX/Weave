# Physics: rigid bodies, contacts, and solvers

## The pipeline

Every rigid-body engine runs roughly the same steps each tick:

1. Integrate forces and velocities (gravity, applied forces).
2. Broad phase: find pairs of objects whose bounds overlap.
3. Narrow phase: for each candidate pair, compute contact points, normals, and penetration depth.
4. Solve: find impulses (or forces) that keep objects from penetrating and satisfy joints and friction.
5. Integrate positions; fire contact events.

The quality of a physics engine is mostly the quality of steps 3 and 4, and whether they stay stable and deterministic.

## Contact solving: the lineage

**Projected Gauss–Seidel (PGS).** Iteratively solve each contact constraint in turn, clamping the impulse so it only pushes. Erin Catto, *Iterative Dynamics with Temporal Coherence*, Game Developers Conference 2005 (**checked**: cited in the GDC bibliography). Catto implemented this in *Tomb Raider: Legend* (**checked**, in his own write-up below).

**Sequential impulses.** Catto's reframing of PGS as applying one impulse at a time per contact, with warm starting from the last tick. Erin Catto, *Fast and Simple Physics using Sequential Impulses*, GDC 2006 (**checked**: PDF on box2d.org). The Box2D engine is built on it.

```rust
// One sequential-impulse step for a single contact along the normal (sketch after Catto 2006).
// Impulse is accumulated and clamped so contacts can only push, never pull.
fn solve_normal(c: &mut Contact, a: &mut Body, b: &mut Body) {
    let vn = (b.v + b.w.cross(c.rb)) - (a.v + a.w.cross(c.ra)); // relative normal velocity
    let mut lambda = -c.mass_normal * (vn.dot(c.n) + c.bias);
    let old = c.accumulated;
    c.accumulated = (old + lambda).max(0.0);                    // clamp: push only
    lambda = c.accumulated - old;
    let p = c.n * lambda;
    a.apply(-p, c.ra); b.apply(p, c.rb);
}
```

**Warm starting.** Reuse the last tick's accumulated impulses as the initial guess for matching contacts. Matching needs contact IDs (the feature that each contact point came from), which Catto's Box2D arbiter stores (**checked**, Catto 2006 slides: "Arbiter… matches new and old contact points using the Contact ID").

**Temporal Gauss–Seidel (TGS) and substeps.** Solve with many small timesteps instead of many iterations per step. The name comes from the PhysX SDK documentation (**checked**: as Catto notes in his Solver2D post). The idea is in Macklin, Storey, Lu, Terdiman, Chentanez, Jeschke, Müller, *Small Steps in Physics Simulation*, SCA 2019 (*memory*, to verify).

**Non-linear Gauss–Seidel (NGS) for position correction.** Position errors (penetration) are corrected separately from velocities, and position impulses are not warm-started, because at equilibrium they should be zero (Catto, Solver2D, **checked**, 2024 Box2D post).

**Extended position-based dynamics (XPBD).** Solve positional constraints directly, with a compliance term that makes stiffness independent of the iteration count. Macklin, Müller, Chentanez, Kim, *XPBD: Position-Based Simulation of Compliant Constrained Dynamics*, MIG 2016 (*memory*). Position-Based Dynamics is Müller et al., *Position Based Dynamics*, JVCIR 2007 (*memory*). Catto's Solver2D post (**checked**) cites the same lineage as an inspiration.

## Collision detection

- **Separating axis theorem (SAT).** Two convex shapes do not overlap if some axis separates their projections. Exact for boxes and polyhedra (Gottschalk, Lin, Manocha, *OBBTree*, SIGGRAPH 1996; *memory*).
- **GJK (Gilbert–Johnson–Keerthi).** Distance and intersection between convex shapes via the Minkowski difference, using only a support function. Gilbert, Johnson, Keerthi, *A Fast Procedure for Computing the Distance Between Complex Objects in Three-Dimensional Space*, IEEE Journal of Robotics and Automation, 1988 (*memory*).
- **EPA (Expanding Polytope Algorithm).** Penetration depth and direction after GJK reports overlap. Van den Bergen, *Proximity Queries and Penetration Depth Computation on 3D Game Objects*, GDC 2001 (*memory*).

GJK support function (sketch): the support point of the Minkowski difference `A − B` in direction `d` is `support_A(d) − support_B(−d)`. Each convex shape needs only its support function, which makes new shape types cheap.

```rust
trait Convex { fn support(&self, dir: Vec3) -> Vec3; }
fn support_diff(a: &impl Convex, b: &impl Convex, dir: Vec3) -> Vec3 {
    a.support(dir) - b.support(-dir)
}
```

- **Broad phase.** Sweep and prune: sort objects on one axis and test only overlapping intervals. David Baraff's thesis, *Dynamic Simulation of Non-Penetrating Rigid Bodies*, Cornell, 1992 (*memory*), is the usual reference. Dynamic BVHs and grids are the alternatives (see `data-and-memory.md`).

## Determinism

Floating-point physics is deterministic on one machine and one compiler build. Across machines it is not guaranteed: fused multiply-add, reordering in parallel reductions, and different math libraries change the last bits, and contacts diverge over time. For a lockstep game (Factorio, `networking.md`) the rules are:

1. Fixed timestep (`loop-and-time.md`).
2. Fixed iteration counts; no early exit on a data-dependent tolerance without a fixed bound.
3. Iteration over bodies and contacts in stable-ID order.
4. Same operation order everywhere; no parallel reduction without a fixed merge order.
5. Use one math path and disable fused operations where the platforms differ, or accept that cross-platform replays are not bit-exact.

Jolt Physics (Jorrit Rouwe; open source; *memory*) and Box2D (MIT, Catto; *checked* via the repository and posts) are the mature open references for these choices.

## Where we stand

The custom rigid-body physics engine is a separate plan (`areas/custom-physics-engine.md`, the user's own planning notes for Roblox Studio). Inside WeaveEngineX, there is no physics module yet. Physics belongs in a crate of its own that depends on `weave-heart` for objects and on the loop rules above. No solver code exists in this repository.

## What we take

1. Sequential impulses with warm starting and contact IDs (Catto, checked).
2. Position correction separate from velocity solving, with no warm start for position (Catto, checked).
3. TGS substeps as the stability option once the basic solver is measured.
4. Convex support functions and GJK/EPA for narrow phase; SAT for boxes.
5. The determinism rules above, each with a test that replays a scene twice and compares the state hash.
