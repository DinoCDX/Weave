# Languages and runtimes for game scripting

## What a script runtime must provide

1. **Execution**: run code the engine did not compile, at a known cost per call.
2. **Data exchange**: read and write engine values (numbers, strings, objects) with a clear cost.
3. **Memory**: bounded, with a rule for who frees what.
4. **Isolation**: a faulty script must not corrupt the engine; some uses also need the script to be unable to touch the file system or network.
5. **Reloading**: change code without restarting, where the engine allows it.

No runtime does all five well. The table at the end compares them.

## Lua

**The language.** Designed in 1993 in Brazil as an in-house extension language. Lua's core is small: Lua 5.1's distribution fits in about 208 KB compressed, which is why it embeds easily (Ierusalimschy, de Figueiredo, Celes, *The Evolution of Lua*, HOPL III, 2007, DOI 10.1145/1238844.1238846; **checked**).

**Design decisions that matter for a game engine** (**checked**, from the same paper and the authors' interviews):

- Tables are the one composite data structure. Objects, arrays, and modules are all tables.
- Coroutines are asymmetric and cooperative. The authors chose them over shared-memory preemptive threads ("we do not believe in multithreading, that is, shared memory with preemption"; Ierusalimschy and de Figueiredo, *Masterminds of Programming*, 2009). For us: scripts do not run in parallel with each other, and a script that yields is resumed by the tick, not by the OS.
- The C API is a stack machine. Binding C/C++ objects takes care, documented in Celes, de Figueiredo, Ierusalimschy, *Binding C/C++ Objects to Lua*, Game Programming Gems 6, 2006 (**checked**: the book's listing on the Lua site).

**Versions.** Lua 5.1 remains the most-embedded version (LuaJIT is 5.1-compatible; *memory*). Lua 5.4 is the current reference (*memory*).

**Costs.** The garbage collector is incremental; its pauses scale with live data. Tables with mixed array and hash parts have predictable but not free access costs (*memory*).

## Python

Embedded CPython has a global interpreter lock and a reference-counting plus cycle-collector memory model (*memory*). Its strengths are tooling and data science; in a real-time loop the GIL and per-call overhead are the limits. Used in engines for tools and editor scripting more often than for per-tick gameplay (*memory*; Blender and Maya use it for tools).

## C# (Unity and .NET)

Unity's scripting runs on Mono or IL2CPP (*memory*). IL2CPP converts C# to C++ for AOT builds, which is why some platforms forbid JIT. The Burst compiler in Unity's DOTS compiles a subset of C# to native code using LLVM (*memory*). Garbage collection is generational; allocation in hot loops is the usual cost (*memory*).

## JavaScript (QuickJS and others)

QuickJS is a small embeddable JavaScript engine (Fabrice Bellard; *memory*). JavaScript has no threads in the browser model and an event-driven loop, which maps to per-tick callbacks. Embedding it is common for UI and modding; its JIT-free interpreter is slower than LuaJIT on numeric code (*memory*).

## WebAssembly

WebAssembly modules run in a sandbox with linear memory, deterministic floating-point semantics in the core profile, and a host-controlled import list (the WebAssembly specification; *memory*). Runtimes include Wasmtime (Bytecode Alliance, Rust) and Wasmi (an interpreter; *memory*, the names and their roles).

Three secondary sources show the pattern in Rust engines and tools: a Rust engine crate (`rusting_engine`) that runs one WebAssembly module per object with Wasmi and no file, network, clock, or random access (*secondary*, `rusting_engine` docs); a sandbox with fuel (per-instruction budget) and an epoch deadline that interrupts a guest in a loop (*secondary*, a sandboxing project's threat model); and a plugin host that grants no ambient authority and limits memory (*secondary*). These confirm the mechanisms. The Wasmtime API details are *memory* and should be checked against Wasmtime's documentation before use.

**Costs.** Calls across the host boundary cost more than calls inside the module. Passing structs means copying into linear memory (*memory*; the component model standardises this, *memory*).

## Native Rust plugins

Compile gameplay as a dynamic library and load it. Full speed, full type safety at the boundary if the boundary is `repr(C)`, but no isolation (a plugin can do anything the engine can) and no stable Rust ABI (*memory*). Covered in `hot-reload.md` and `sandboxing-and-determinism.md`.

## GDScript (Godot)

Godot's own language, a Python-like dynamically typed script with a compiler to bytecode and optional static typing (*memory*). The editor integration (debugger, autocomplete, the script editor in `editor.md`) is the part we port; the language itself we would not copy.

## Comparison

| Runtime | Speed (relative, memory) | Isolation | Reload | Determinism | Embedding cost | Fit for us |
|---|---|---|---|---|---|---|
| Lua 5.4 | fast interpreter | none without restrictions | source reload | deterministic if no OS time/random | small | strong candidate |
| LuaJIT | very fast, JIT | none | source reload | JIT floating point differs by platform | small | fast path, platform risk |
| Python | slow per call | none | module reload | GIL, no threads for scripts | large | tooling only |
| C# (Mono/IL2CPP) | fast, GC | none | domain reload | GC timing | large | not for a Rust engine |
| QuickJS | medium | none | source reload | deterministic core | small | UI or modding |
| WebAssembly | medium, host boundary cost | strong (fuel, memory limits) | module swap | deterministic floats | medium | modding, untrusted code |
| Native Rust dylib | fastest | none | library swap | as the engine's code | none | our default today |

## Our position

The plan (`plan.md`) keeps scripts as typed Rust, registered at compile time. That covers the first-party gameplay. A second layer is needed for designers and modders: a sandboxed runtime. The decision between Lua (familiar, small, deterministic with rules) and WebAssembly (strong isolation, more setup) is written in `plan.md`, with the measurement that settles it.

## What we take

1. Keep typed Rust scripts as the first-party layer (already done).
2. For the second layer, evaluate Lua 5.4 and WebAssembly against the same three test scripts: a per-tick movement script, an event-heavy script, and a malicious script that loops forever. Score each on call cost, isolation, and determinism.
3. Never ship a runtime whose floating-point behaviour differs between platforms inside the simulation without a deterministic profile.
