# Sandboxing, isolation, and determinism

Scripts are code the engine did not compile. Three properties must hold for them: they cannot hang the engine, they cannot corrupt engine state beyond their own objects, and (for a lockstep or replay game) they produce the same result on every run. These are separate problems with separate mechanisms.

## Resource limits

- **Instruction budget (fuel).** The runtime counts executed instructions and stops the script when the budget is spent. Deterministic, because the count does not depend on the clock. The WebAssembly sandboxes described in `languages-and-vms.md` do this (*secondary*: a sandboxing project's threat model, which states that a run cannot execute more instructions than its fuel budget, and that time inside host calls is not counted by fuel).
- **Wall-clock watchdog (epoch).** A separate timer interrupts the guest at its next loop check. Not deterministic (it depends on time), so it is a last resort, and a timeout must mark the script as failed, not retry it (*secondary*, same source: "two independent fences").
- **Memory limit.** The runtime caps the guest's memory growth (Wasmtime's resource limiter; *memory*, to verify the API).
- **Host-call budget.** Time spent in engine calls is outside fuel, so every engine call that a script can make needs its own cost (the threat model's warning, *secondary*).

Rule for us: every script call has an instruction budget per tick and a memory limit per script. A script that exceeds either is stopped for the rest of the tick, reported in the Output dock, and disabled after N consecutive failures (N to be chosen by measurement).

## Isolation: what a script may touch

Capability model: a script receives only the handles it was granted. Examples of capabilities: read a field of its own object, emit an event, play a sound. No ambient authority: no file system, no network, no clock, no random numbers unless granted.

- The `rusting_engine` example (*secondary*) grants a WebAssembly script read and write of reflected component fields, plus named input actions, and denies files, network, clock and random numbers.
- Lua can be restricted by removing libraries from the environment before running a script. Known weak points: functions exposed to scripts carry their own authority, and debug facilities must be removed explicitly (*memory*).

## Errors and containment

Our heart already defines a containment rule (`D-37` to `D-41`, in `docs/decisions.md`): a panic in debug disables the script and reports it; a release build propagates. A scripting layer needs the same rule for every runtime, with the failure recorded in the world so a reload or a save knows the script was disabled.

Partial state: a script that fails halfway through a tick may have written some fields. Two options:

1. **Transactional writes.** Scripts write to a per-tick command buffer; the buffer is applied only if the script finishes. Our lifecycle already uses a command buffer applied at the frame boundary (`D-24`, `D-26`).
2. **Accept partial writes** and mark the affected objects dirty for the editor. Simpler, weaker.

We would take option 1 for any runtime that is not trusted.

## Determinism

A script is deterministic if the same inputs and the same starting state always produce the same outputs. The sources of nondeterminism and their rules:

| Source | Rule |
|---|---|
| Wall-clock time | Scripts read time only from the tick counter. |
| Random numbers | A seeded generator owned by the world; the seed is part of the saved state. |
| Iteration order | Objects and components iterate by stable ID, never by memory address or hash order. |
| Floating-point | Use a deterministic profile (WebAssembly's core floats are deterministic in the sense of IEEE 754 without fused operations; *memory*). Avoid platform math functions (`sin`, `pow`) inside the simulation, or use a software implementation. |
| Concurrency | Scripts run on one thread in a fixed order. No shared memory between scripts. |
| Hash maps | Use ordered maps or sort keys before iteration. |
| Integer overflow | Define the behaviour (wrap or trap) and enforce it. |

Factorio's developers describe these same rules as the source of their desyncs (*Friday Facts #188* and *#415*, **checked**, `networking.md`).

**Test.** Run a script set twice on the same inputs with a different thread count and a different memory layout, and compare the state hash per tick. Any difference is a determinism bug.

## Hot reload and determinism

A reload changes behaviour, so it must be recorded: the replay log stores the script version used at each tick. Without that, a replay after a reload is not the same game. Covered in `hot-reload.md`.

## Permissions for modding

Modded scripts run in the sandboxed runtime with a capability list shown to the user before install. The list is the security boundary; the runtime enforces it. The rule for capabilities: grant by name, deny by default, log every denied call.

## What we take

1. Instruction budget per script per tick and memory limit per script, from the start of any second-layer runtime.
2. Epoch timeout as the wall-clock fence, marking the script failed, not retried.
3. Command-buffer writes for untrusted scripts (option 1 above).
4. The determinism table above, with the cross-run test.
5. Capability lists for modded scripts, deny by default, logged.
