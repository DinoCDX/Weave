# Animation research

Character and object animation, from the skeleton to the crowd. Each document gives the mechanism, its sources with status, the trade-offs, what it costs on the reference GPU and CPU, and what we would take.

| Document | Covers |
|---|---|
| `kinematics-and-ik.md` | Forward kinematics, inverse kinematics (CCD, FABRIK, two-bone, Jacobian methods, full-body IK), constraints, foot placement |
| `procedural-and-physics.md` | Secondary motion (springs, jiggle), procedural gait, physics-driven and physically simulated characters (SIMBICON, DeepMimic), ragdolls and blends |
| `skinning-and-deformation.md` | Linear blend skinning, dual quaternion skinning, GPU skinning, blend shapes, facial animation (FACS, ARKit shapes), vertex animation textures |
| `compression-and-data.md` | Animation compression: quaternion encoding, keyframe reduction, error metrics, the Animation Compression Library (ACL), memory budgets |
| `crowds-and-lod.md` | Crowd simulation, Unreal's Mass framework, LOD by representation (skeletal, reduced, instanced, impostor), animation update budgets, the Animation Budget Allocator |
| `state-and-blending.md` | State machines, blend spaces, inertialization, motion matching (summarised; full detail in `research/core/animation.md`) |
| `plan.md` | What we take, in phase order, with the measurements that decide each step |

Status keys: **checked** (confirmed by search or source), **memory** (from knowledge), **secondary** (press, forum, or third-party). Full bibliography in `../sources.md`.
