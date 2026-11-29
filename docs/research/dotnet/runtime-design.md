# Runtime design for a C# scripting layer

## Handles, not references

Managed code must not hold a pointer into engine storage. Each engine object crossing the boundary is a handle: an index into a table plus a generation number. The generation changes when a slot is reused, so a stale handle fails cleanly instead of reaching a new object. This matches the rule in `research/scripting/bindings-and-reflection.md` and is the most important safety property of the layer.

```csharp
// Managed side of a handle (sketch). The native side owns the table.
public readonly struct ObjectRef {
    public readonly uint Index;
    public readonly uint Generation;
    public bool IsValid => Native.IsAlive(Index, Generation);
}
```

## Garbage collection

The .NET garbage collector runs in managed memory. Two boundary rules keep it sound:

- **Native objects are not collected by the GC.** A managed wrapper that owns native memory must release it deterministically (a `Dispose` pattern, or the engine's own lifetime). Relying on finalisers for native resources is wrong (*memory*; the .NET guidance on `IDisposable` and finalisers).
- **Managed objects handed to native code must be pinned or referenced by a root.** Otherwise the collector can move or free them. The usual approach is a handle table on the managed side that holds the objects (*memory*).

For determinism (`research/core/loop-and-time.md`), the collector's timing must not affect simulation. Options: run collection only at fixed points in the tick (`GC.Collect` under a fixed schedule, or the `GCSettings` latency modes; *memory*), keep per-tick allocation near zero (pool the per-tick data), and forbid finalisers in simulation code. Measure the GC pause distribution under the scripts benchmark before committing.

## Interop cost

Every call from native to managed through a function pointer costs a transition (the runtime checks and sets up the frame), and every call from managed to native through P/Invoke or a function pointer costs a similar transition (*memory*; the cost depends on the runtime version and on marshalling). Rules:

1. Batch: one call per system per tick, passing a span over native data, not one call per object.
2. Blittable types only in the hot path (primitive numbers and structs with fixed layout). Strings and classes allocate and marshal.
3. Measure the empty-call baseline first (`research/scripting/performance-and-gc.md` describes the method).

## Hot reload

.NET supports a limited form of hot reload: method body edits in a running process (Edit and Continue, Hot Reload in .NET 6 and later; *memory*, the .NET documentation on Hot Reload). Unloading assemblies needs an `AssemblyLoadContext` that can be unloaded (*memory*). The practical design: each script assembly loads in its own collectible `AssemblyLoadContext`; a reload loads the new assembly, migrates state through the state contract (`research/scripting/hot-reload.md`), and unloads the old context at the frame boundary.

Unloading is not instant: objects still referenced from outside keep the context alive. The handle table must drop references to a context's objects before the unload is attempted (*memory*).

## Sandboxing

.NET has no built-in sandbox for full-trust code. Code that must be restricted needs one of: a separate process, a capability layer in the engine API (the script can only call engine functions it is granted), or a restricted runtime. Code access security is not available in modern .NET (*memory*; the .NET documentation on the removal of CAS). For modding, the capability layer is the realistic option, with the same deny-by-default rule as the other runtimes (`research/scripting/sandboxing-and-determinism.md`).

## Determinism

Floating point in .NET follows IEEE 754; the JIT may use fused multiply-add on hardware that has it, which changes results across machines (*memory*). The simulation rules (fixed order, seeded randomness, stable iteration) apply unchanged. For lockstep, either disable FMA contraction where the platform allows it or keep the simulation in native code and use C# for logic that is order-independent.

## Native AOT

Native AOT compiles the managed code to a native library ahead of time (*memory*). It removes the runtime-installation requirement and the JIT restriction, and it is the deployment target for consoles and iOS-style restrictions (*memory*). The costs: reflection is trimmed (so the registry must be generated, not discovered at run time), dynamic loading of new assemblies (hot reload) is not available, and not every library is compatible. The layer therefore needs two modes: JIT with hot reload for development, and Native AOT for shipping, with the same source code and the same tests run in both.

## Threads

The runtime's threads and ours must not share simulation state. Scripts run on the simulation thread in a fixed order (`research/scripting/sandboxing-and-determinism.md`). Background tasks (asset loading, pathfinding) run through a queue that returns results at a tick boundary.

## What we take

1. Handles with generations for every engine object crossing into C#.
2. Deterministic native release of native resources; no finalisers in the simulation.
3. Batched, blittable interop with a measured transition cost.
4. Collectible `AssemblyLoadContext` per script assembly for hot reload, with the state contract.
5. Two build modes: JIT with hot reload for development, Native AOT for shipping, tested with the same suite.
6. Deny-by-default capabilities for modded code; no reliance on code access security.
