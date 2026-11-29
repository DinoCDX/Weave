# Script performance and garbage collection

## Where script time goes

A script's cost has four parts: the instructions it runs, the calls it makes across the boundary, the allocation it does, and the garbage collector's work to free that allocation. Optimising the wrong one wastes effort. Measure each separately.

## Interpreters, JITs, and AOT

- **Interpreter.** Executes bytecode one instruction at a time. Simple and portable. Lua 5.4's interpreter is among the fastest for its class (*memory*).
- **JIT (just-in-time).** Generates machine code at run time for hot functions. LuaJIT is the best-known example (Mike Pall; *memory*); it is much faster than the interpreter on numeric code and is restricted on some platforms that forbid writable-executable memory (*memory*; console and iOS restrictions).
- **AOT (ahead-of-time).** Compiles to native code at build time. Our typed Rust scripts are AOT by construction. Unity's IL2CPP is AOT C# (*memory*).

Platform constraints decide much of this: JIT is unavailable on several console and mobile targets (*memory*), so any JIT runtime needs an interpreter fallback with identical results.

## Garbage collection

- **Reference counting** (CPython, Swift): deterministic freeing at the moment the count reaches zero; cycles need a separate collector.
- **Tracing, stop-the-world:** simple, pauses proportional to live data.
- **Incremental and generational:** Lua's collector is incremental (work is spread over allocations); .NET and Unity's Mono use generational collection (*memory*). Generational collection assumes most objects die young.

**Determinism warning.** GC timing depends on allocation history and, in some collectors, on timing. Finalisers, weak tables, and timed collection can make a script's behaviour depend on when the collector runs. For lockstep or replay, either disable automatic collection and run it at fixed points in the tick, or forbid finalisers in scripts (*memory*; this is a rule most deterministic engines adopt).

## Allocation discipline

- Preallocate per-tick scratch tables and reuse them.
- Pass numbers, not tables, across the boundary on hot paths.
- Strings are the usual hidden allocation: avoid building names in per-tick code.

## Call overhead

Each runtime has a baseline cost for an empty call across the boundary. That baseline, multiplied by calls per tick, is the first budget to check. Typical order of magnitude (*memory*; measure before using): a native Rust call is a few nanoseconds; a Lua C function call is tens of nanoseconds; a WebAssembly host call is tens to hundreds (depends on copying). These are not measured here.

## Measuring

A script benchmark needs:

1. A fixed set of scripts: a movement script (numbers only), an event-heavy script (many small calls), a table-heavy script (allocation), and a looping script (instruction budget).
2. Counts: 1,000 and 10,000 objects with one script each, per tick.
3. Output: time per tick, allocations per tick, GC time per tick, and the boundary-call count.
4. The same run on the reference CPU (the development VM is one vCPU at 2.3 GHz, `benchmarks.md`), with the command recorded.

Nothing in this document is measured for WeaveEngineX yet. The benchmark above should be written before any second-layer runtime is chosen, so the choice rests on numbers.

## Frame budget

Scripts share the tick with physics, AI, and animation. Set a per-system budget (for example, scripts at most 2 ms of a 16.7 ms frame on the reference machine) and report overruns in the Output dock. A system that exceeds its budget is a bug to fix, not a reason to skip the check.

## What we take

1. The four-part cost split above, measured separately, in the benchmark.
2. Scratch reuse and number-first APIs as coding rules for script bindings.
3. No finalisers, and GC at fixed tick points, for any runtime used in the simulation.
4. A per-system frame budget with overruns reported in the editor.
