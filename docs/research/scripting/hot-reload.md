# Hot reload

Hot reload changes code or data while the program runs. For a game it cuts iteration time from minutes to seconds, which is why every engine that ships a scripting layer has some form of it.

## Four techniques

### 1. Interpreted source reload

The runtime reads new source, compiles it, and swaps the functions in the live environment. Lua and Python do this directly. The hard part is state: variables that hold old functions, or data shaped by an old version. The usual rule is to keep state in tables or in the engine, and to rebind functions, not values.

### 2. Native library swap

Compile gameplay as a dynamic library. At a frame boundary, unload the old library and load the new one, then re-resolve the entry points (`libloading` in Rust; *memory*). Constraints:

- **No stable Rust ABI.** A library and the engine must be built with the same compiler and the same type layouts. The boundary must be `extern "C"` with `#[repr(C)]` types, or the reload is undefined behaviour (*memory*; the Rust reference's section on type layout).
- **State must live outside the library.** Data allocated by the library and referenced after unload dangles. The engine owns the world; the library holds functions only.
- **Unload is not free.** Threads, callbacks, and statics in the library must be stopped first.

Bevy's hot-reload work for assets and systems follows this model (*memory*; Bevy's dynamic linking documentation).

### 3. Module swap with a state contract

Each script is a module with an explicit state type, serialised by the engine. On reload, the old state is saved, the new module loads, and the state is migrated (renamed fields, defaults for new fields). This is the model most modding ecosystems use, and it is the only one that works for sandboxed runtimes (WebAssembly modules are replaced whole; *memory*).

### 4. Data reload

Reload data without code: scene files, materials, tuning tables. Our shader hot reload (`weave-eye`, `D-88` to `D-90`, checked in `docs/decisions.md`) keeps the last good pipeline when a new shader fails to compile. The same rule applies to data: a failed reload keeps the last valid state and reports the error.

## Frame-boundary rule

All four techniques must swap code at a frame boundary, never mid-tick. A reload in the middle of a tick leaves half-updated state. Our tick is the unit of change (`loop-and-time.md`); a reload request is queued and applied before the next tick.

## Schema and state migration

When a script's state type changes, reloads must decide what happens to old values. Options, in order of safety:

1. Refuse the reload with the changed fields named (what `weave-loom` does for scene schemas, `D-S14`; tested).
2. Migrate with declared defaults and renames, written by the author.
3. Discard state and reinitialise (acceptable for pure tooling, not for live gameplay).

Our scene format already refuses a changed schema; the script state contract should follow the same rule.

## Editor integration

The editor needs three things: a watch on the script's source file, a rebuild or re-read, and a notification in the Output dock with the outcome. Godot's editor reloads GDScript on save; Unity reloads after a domain reload with a compile step (*memory* for both).

## Failure modes

- A reload that compiles but panics on the first tick: the engine must roll back to the previous library or module, not leave the object without behaviour.
- A library that holds a lock or a file handle when unloaded: the unload must wait or fail cleanly.
- A changed component layout: the schema check above catches it before the new code runs.

## What we take

1. **Shader and data reload:** keep (done).
2. **Native script reload** (planned): dynamic library loaded from `scripts/`, `repr(C)` entry points, state owned by the world, reload queued to the frame boundary, rollback to the last good library on failure. Test: reload a script 1000 times during a run and check the world's state hash is unchanged by reload itself.
3. **State contract** for module-based scripts (second-layer runtime): the same refuse-or-migrate rule as the scene schema.
