# Core mechanics of game engines

The mechanisms every engine depends on, separate from any one feature. Each document covers: how the mechanism works, the sources (with status), the trade-offs, what we would take, and where WeaveEngineX stands.

| Document | Covers |
|---|---|
| `loop-and-time.md` | The frame loop, fixed timesteps, interpolation, frame pacing, the spiral of death |
| `data-and-memory.md` | Data layout (SoA, archetypes, cache lines), allocators, spatial structures, job systems and task graphs |
| `physics.md` | Rigid bodies, contacts, the solver family (PGS, sequential impulses, TGS, XPBD), collision detection, determinism |
| `animation.md` | Skeletal skinning, state machines, blending, motion matching, learned motion matching, physics-driven characters |
| `networking.md` | Lockstep, client prediction and reconciliation, lag compensation, rollback, snapshot interpolation |
| `scripting-and-tooling.md` | Script VMs and hot reload, reflection and serialisation, asset pipelines, streaming, render and frame graphs |
| `audio.md` | The real-time audio thread, spatialisation, HRTF, occlusion |

Status keys: **checked** (confirmed by search or source), **memory** (from knowledge, not yet confirmed), **secondary** (press or third-party). `docs/research/sources.md` lists every entry with its status.

Code in these documents is a sketch of the idea, not tested code. Where we have code today, the document says where it is.
