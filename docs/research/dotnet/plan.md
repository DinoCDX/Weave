# C# plan for WeaveEngineX

The goal: a C# layer that lets people from Unity and Godot start quickly, and that keeps the determinism and isolation rules the rest of the engine depends on.

## Decisions in order

1. **Host**: the supported `hostfxr` path (`hosting.md`). Development first, with framework-dependent hosting.
2. **API surface**: lifecycle names and types that match Unity and Godot where the semantics match, generated from the reflection registry (`engine-compatibility.md`).
3. **Handles**: generation-checked handles for every engine object (`runtime-design.md`).
4. **Interop**: batched, blittable calls, with the empty-call baseline measured (`runtime-design.md`).
5. **Hot reload**: collectible `AssemblyLoadContext` per script assembly, with the state contract (`research/scripting/hot-reload.md`).
6. **Shipping**: Native AOT, evaluated against the same tests as the development build.

## Evidence needed

- The empty-call baseline across the boundary, on the reference CPU (one vCPU, 2.3 GHz, `benchmarks.md`).
- The GC pause distribution under the scripts benchmark (`research/scripting/performance-and-gc.md`).
- A migration test: a Unity script, a Godot script, and an Unreal-style script, each ported and run to the same expected state.
- A Native AOT build of the test set, with its size and reflection-trim report.

## Relationship to the other scripting layers

- Layer 1 (typed Rust) remains the first-party layer.
- C# is a further layer, aimed at migration and at teams who prefer it. It is not a replacement for layer 2 (Lua or WebAssembly, `research/scripting/plan.md`). The three are decided together, because each has a different cost profile: C# is the richest API, Lua is the smallest, WebAssembly is the strictest.
- The determinism rules, budgets, and capability lists apply to C# exactly as to the other layers.

## What would change this plan

- A measured transition cost that makes per-object calls too slow: keep the batched API and reduce the surface.
- Native AOT reflection trimming that breaks the generated registry: generate the registry at build time, not run time.
- A shipping platform that cannot run the chosen mode: the platform decides, and the layer ships on the other mode there.
