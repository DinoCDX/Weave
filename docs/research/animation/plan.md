# Animation plan for WeaveEngineX

What we take, in order, each step with the measurement that decides it. Each step is a checklist item (`docs/checklist.md`) and a decision record when it lands.

## Phase A: the skeleton (no renderer needed to test)

1. Joint hierarchy with a parent-first layout and a rule test (every parent index is smaller than its child's).
2. Forward kinematics, tested against hand-computed poses.
3. Two-bone analytic IK with pole vectors. Tests: reachable targets land exactly; unreachable targets end at the closest point.
4. FABRIK for longer chains. Test: a straight chain against the analytic answer.

## Phase B: skinning and clips

5. Linear blend skinning with four weights per vertex. Test: the rest pose renders the bind pose.
6. Clip format with smallest-three quaternions and segmenting from the first version (`compression-and-data.md`). Test: decode error on the corpus stays under the tolerance, with the mesh-based metric.
7. Keyframe reduction with a fallback to uncompressed clips over tolerance.
8. Compute skinning once a skeleton is drawn in more than one pass (depth, shadows, main).

## Phase C: behaviour

9. State machine with quaternion blends and local-space layering; tests for the blend midpoint and the additive layer.
10. Inertialization for transitions.
11. Blend spaces (two-dimensional blends between samples).
12. Foot placement: per-foot IK with ground smoothing, after phase A's IK exists.
13. Damped springs for secondary motion (fixed step; test for frame-rate independence).

## Phase D: procedural and physics

14. Partial ragdoll blending, after the physics engine (`research/core/physics.md`).
15. SIMBICON-style controller as the first physics-driven character (test: N steps on flat ground without falling).
16. Motion matching (`research/core/animation.md`), with its search cost measured on the reference CPU.
17. Learned motion matching as a research track; its inference cost measured before any adoption.

## Phase E: crowds and LOD

18. Animation budget per frame, by significance, with overruns reported in the Output dock.
19. Four representations: skeletal, reduced skeletal, VAT on instanced meshes, impostors; dithered or crossfaded transitions.
20. Crowd simulation: flocking and RVO over spatial cells, after the navigation layer.
21. Benchmarks at 100, 1,000 and 10,000 agents with the representation mix recorded.

## Phase F: faces

22. Blend shapes with sparse, quantised offsets; ARKit-compatible shape names for interchange.

## Measurements that decide the phases

- Phase B: bytes per second of animation per character, and decode time per character per frame on the reference CPU.
- Phase C: state-machine evaluation cost per character per tick, against the animation budget.
- Phase D: physics-controller cost per character, and whether a crowd of physics characters is affordable (expected no; to measure).
- Phase E: frame time at 100, 1,000 and 10,000 agents for each representation band.

## What would change this plan

- A measured twist artifact in phase B: move dual quaternion skinning earlier.
- A crowd that is GPU-bound rather than CPU-bound: move VAT and impostors earlier, and reduce CPU animation further.
- A learned controller whose inference fits the budget on the reference CPU: move it into phase D.
