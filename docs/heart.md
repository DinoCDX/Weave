# weave-heart: the tick, time, groups, and state hash

This is the reference for the engine core's frame model and its state. It describes what the code does now. Plans for later work are in `research/components/` and `research/core/`.

## The tick

`Runtime::tick(dt, listener)` runs one simulation step. It increments the tick counter, sets the time view (`delta`, `elapsed`), and runs the lifecycle stages in order: intake, late start, load, enable, ready, update, late update, disable, unload.

`Runtime::tick_count()` returns how many ticks have run. It is part of the state hash.

## Fixed timestep

`FixedClock` (`src/clock.rs`) turns the real frame time into a whole number of fixed steps.

- `FixedClock::new(step, max_steps)`: the step in seconds (positive, finite) and the most steps one frame may run.
- `advance(frame_seconds) -> steps`: the frame time is clamped to `[0, frame_clamp]` (default 0.25 s; non-finite and negative frames count as zero). Whole steps are returned and the remainder is kept for the next frame. If more steps are due than `max_steps`, the excess time is discarded. That is the spiral-of-death guard (`research/core/loop-and-time.md`).
- `alpha()`: the fraction of a step left over, in `[0, 1)`, for drawing between two ticks.

`Runtime::advance(&mut clock, frame_seconds, listener) -> Advance` runs the steps `advance` returned, each as a tick with the fixed `dt`, and returns `Advance { steps, alpha, issues }`. Given the same frame sequence, the same steps run, so two runs with the same inputs end in the same state.

Step boundaries use a tolerance of 1e-9 steps, so a frame that is exactly a whole number of steps is not one step short because of floating-point rounding.

## Object groups

A group is a named set of objects (`src/groups.rs`). An object can belong to several groups.

- `join_group(object, name) -> Result<bool, GroupError>`: returns true if membership changed. Names must be non-empty, at most 64 bytes, and must not start or end with a space.
- `leave_group(object, name) -> bool`.
- `is_in_group`, `groups_of` (sorted by name), `group_members` (in `ObjectId` order), `group_names`.
- `set_group_persistent(name, flag) -> Result<bool, GroupError>` and `group_is_persistent(name)`. The flag only records intent; writing persistent groups into a file is part of the file-format work.

Rules:

- A despawned object leaves every group it was in, in the same walk that removes it.
- A group keeps its name after its last member leaves. The name is part of the state.
- A change that is refused, or that changes nothing, does not move the revision.
- Members always come back in `ObjectId` order, never in insertion order.

Not built yet: deferred group calls (a call made inside a group call waits for the tick boundary), and group membership in the scene file.

## State hash

`Runtime::state_hash()` is a 64-bit FNV-1a hash of the state the heart can see. `Runtime::hash_into(&mut StateHasher)` lets a caller add more.

The hash covers, in `ObjectId` order: the tick counter; each object's ID, name, and parent; its transform (floats by bit pattern, so `-0.0` and `0.0` differ); its script attachments in order; its groups; whether it is loaded, enabled, and ready. Then the group names and their persistence flags.

Components are included once a type is registered: `Runtime::register_component_hash::<C>(name)` adds a hasher for that type. Each object's value of the type is hashed through `Component::to_values` with a tag per value kind, and an absent component hashes as absent. Unregistered components are not hashed. Registration order is part of the hash, so register the same types in the same order in every run.

The world's seed is also part of the state, and drawing random numbers changes it.

`StateHasher` (`src/hash.rs`) hashes strings with a length prefix and floats by bit pattern. The implementation is checked against the published FNV-1a test vectors.

## Random numbers

Each runtime owns a seeded generator (`WorldRandom`, SplitMix64, `src/random.rs`). `Runtime::reseed`, `random_u64`, `random_unit` (in `[0, 1)`), and `random_below` draw from it. Two runtimes with the same seed and the same draws give the same numbers. The first output for seed zero is checked against the published SplitMix64 value.

Scripts must draw from this generator, never from the operating system, so replays and lockstep peers agree (`research/scripting/sandboxing-and-determinism.md`).

## Handles

An `ObjectHandle` wraps a `hecs` entity, which carries a generation. When an object is despawned, its slot can be reused, but the old handle no longer matches: `contains`, `name`, `set_transform`, `rename` and `reparent` all refuse it, and group calls refuse it with `StaleObject`. `tests/handles.rs` checks this after a slot is reused. The generation check the scripting plan asks for is therefore already in place for the heart; the stable `ObjectId` is a separate, file-level identity.

## Performance

The unified bencher (`cargo run --release -p bench`) now measures these on the reference scene (`benchmarks.md`, R-002). Earlier figures came from `examples/heart-bench` (C-004 and C-005):

- The per-object tick cost on a plain and a fully scripted scene.
- Component churn on unloaded objects: about 74 ns per insert or remove on the development VM, which is the cost of an archetype move.

Loaded objects refuse component removal (`remove_component`), so churn is measured on unloaded objects only.

## Tests

- `tests/groups.rs`: membership, id order, despawn cleanup, persistence flag, name validation, revision movement, stale handles.
- `tests/state_hash.rs`: equal construction gives equal hashes, transforms, `-0.0`, groups, persistence, ticks, and two runs agreeing tick by tick.
- `tests/advance.rs`: the fixed-step advance, the step cap, issue reporting, and two runtimes fed the same frames.
- `src/clock.rs`, `src/hash.rs`, `src/random.rs` unit tests: the clock's steps, leftover time, clamping, invalid configuration, the hash test vectors, and the SplitMix64 vector.
- `tests/handles.rs`: stale handles after slot reuse, and stale renames and reparents.
- The derive-based tests (components, determinism, derive, commands, ergonomics, editor queries) live in `crates/weave-heart-tests`, because the heart may not depend on `weave-macros`, not even as a dev-dependency.

## Not built yet

- Deferred group calls (a group call made during a tick waits for the tick boundary) and group membership in files.
- A per-tick allocation rule is measured, not enforced: the bencher counts allocations per tick, and the steady-state scripted scene allocates 0.00 per tick (R-004). The first tick, which loads objects, is outside that measurement. A test that fails on regression is still to do.
- Parallel system execution and its merge order.
