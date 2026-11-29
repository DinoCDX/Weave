# Scripting systems

Gameplay code is the part of an engine that changes most often and is written by the most people, often not the engine team. This folder covers how scripting systems are built, what the major engines do, what the sandbox and determinism rules must be, and what we will take.

| Document | Covers |
|---|---|
| `languages-and-vms.md` | Embedded languages and runtimes: Lua, Python, C#, JavaScript, WebAssembly, native Rust plugins, GDScript; cost and capability comparison |
| `hot-reload.md` | Reloading code and data without restarting: native libraries, interpreted source, module swaps, state migration |
| `behavior-systems.md` | Finite state machines, hierarchical state machines, behaviour trees, planning (GOAP and STRIPS), utility AI, HTN, statecharts |
| `visual-scripting.md` | Node graphs over code: Blueprints, Unity Visual Scripting, GDScript visual tools; compiling graphs to a typed IR |
| `sandboxing-and-determinism.md` | Resource limits, isolation, deterministic scripts, error containment |
| `bindings-and-reflection.md` | How the engine exposes types to scripts: reflection, generated bindings, handles, marshalling cost |
| `performance-and-gc.md` | Call overhead, garbage collection, JIT and interpreters, and how to measure script cost |
| `plan.md` | The decisions for WeaveEngineX, in order, with their evidence |

Status keys: **checked** (confirmed by search or source), **memory** (from knowledge), **secondary** (third-party or press). The sources are numbered in `../sources.md`.
