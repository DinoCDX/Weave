# Scripting plan for WeaveEngineX

The decisions in order, each with its evidence and what would change it. A decision is recorded in `docs/decisions.md` when its first step lands.

## Layer 1: first-party gameplay (decided)

**Decision.** Gameplay code is typed Rust, compiled with the engine, and registered by name (`weave-heart`). Scripts declare the services they use (`D-37`–`D-41`), and a panic disables the script in debug builds.

**Evidence.** Rust scripts give static checks, direct calls, and no boundary cost. Lua's own authors describe the same trade-off in embedding: a small, well-defined boundary (`languages-and-vms.md`).

**What changes it.** A need for gameplay written by people who do not build the engine. That is layer 2.

## Layer 2: designers and modders (to decide)

**Decision needed.** A sandboxed runtime for code that is not compiled with the engine. Candidates: Lua 5.4 and WebAssembly. The choice is made by the benchmark below, not by preference.

**Evaluation plan.**

1. Write the same three scripts for each candidate: a per-tick movement script (numbers only), an event-heavy script (100 small engine calls per tick), and a hostile script (an infinite loop, and a huge allocation).
2. Score each on: calls per tick at 1,000 and 10,000 objects (`performance-and-gc.md`), allocation per tick, isolation (can the script reach anything it was not granted), determinism (same state hash across two runs and two thread counts), and reload behaviour (`hot-reload.md`).
3. Record the result as a benchmark (`benchmarks.md`, with its command and hardware) and a decision.

**Current lean (memory, to verify with the benchmark).** Lua 5.4 is smaller to embed and faster to call on numeric code; WebAssembly gives stronger isolation and fuel-based limits without relying on removing functions from an environment. For untrusted mods, isolation weighs most, so WebAssembly is the likely answer for mods, and Lua may be the answer for first-party data-driven scripts. The benchmark decides.

## Layer 2b: native reload (planned, before layer 2)

Reload of first-party Rust gameplay as a dynamic library, at the frame boundary, with rollback on failure (`hot-reload.md`). It is the faster route for developers, and it needs no new runtime.

**Test.** A reload 1,000 times during a run; the state hash must match a run with no reloads.

## Behaviour (planned, after the first-party layer)

1. Behaviour tree as the first AI system (`behavior-systems.md`), with the running path visible in the editor.
2. GOAP as an optional planner, on a schedule, with stable tie-breaking.
3. Designer tools as views over the tree data, not a separate language.

## Visual scripting (deferred)

Only after the typed API is stable and the typed IR exists (`visual-scripting.md`). Graphs are a view over the same IR as text.

## Bindings (planned)

1. Reflection from the registry as the one source (`bindings-and-reflection.md`), extended with script-visible names and doc strings.
2. Stable-ID handles with a generation counter before scripts can delete objects.
3. Generated bindings in the build.

## Rules that apply to every layer

- **Determinism** (`sandboxing-and-determinism.md`): no wall-clock time, seeded randomness, stable iteration order, and a state-hash test in CI.
- **Budgets** (`sandboxing-and-determinism.md`): an instruction budget and a memory limit per script per tick; overruns stop the script and are reported.
- **Containment**: a failed script is disabled and reported; the world stays consistent.
- **No finalisers** in any runtime used in the simulation; GC, if any, at fixed tick points.

## Order of work

1. The determinism rules and the state hash in `weave-heart` (shared with the networking plan).
2. Native script reload, with its test.
3. The three-script benchmark for layer 2, run on the reference CPU, and the decision recorded.
4. Command-buffer writes and capability lists, then the chosen layer-2 runtime.
5. Behaviour tree, then GOAP.
6. Bindings generated from the registry.
7. Visual scripting as a view over the IR.

## What would change this plan

- A measured boundary cost that makes layer 2 too slow for per-tick use: keep it for events and content, and move hot logic to layer 1.
- A platform (console or mobile) that forbids the chosen runtime's execution model: choose an interpreter with identical results on every platform.
- Evidence that designers need a visual tool before they need a text API: move visual scripting earlier, still as a view over the IR.
