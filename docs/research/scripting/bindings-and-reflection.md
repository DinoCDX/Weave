# Bindings and reflection: how engine types reach scripts

Scripts need to call engine functions and read engine data. The binding layer decides how much of the type system survives that boundary, and what each call costs.

## Reflection

Reflection exposes type information at run time: names, field types, defaults, and documentation. Engines use it for the editor's inspector, the scene and asset formats, undo, and script bindings. Unreal's `UCLASS`/`UPROPERTY` macros and Unity's serialised fields are the well-known forms (*memory*). Godot's `ClassDB` is the same idea (*memory*).

In WeaveEngineX, the derive macro in `weave-macros` generates a component's schema name, field names, and a schema hash, and the `SceneRegistry` in `weave-loom` holds them. Reflection in this sense exists; it is the surface a binding layer would read.

## Generated bindings

A generator reads the reflection data (or Rust's own `#[derive]` output) and emits the glue for each runtime: a Lua table with a method per function, or a WebAssembly import list. Two costs to plan for:

- Generated code is large and must be regenerated on every API change. Make the generator part of the build.
- The generator's output is part of the API contract. Changing a generated name is a breaking change for every script.

Tools: `mlua` (Rust bindings to Lua; *memory*) generates userdata wrappers from annotated types; `wasm-bindgen` does the same for JavaScript (*memory*).

## Handles, not pointers

Scripts must never hold a raw pointer into engine storage. They hold a handle: a stable object ID, or an ID plus a generation number that detects reuse after deletion. Our `ObjectId` is stable and unique within a world, which is the first half of the rule (`weaver-editor`, `weave-heart`). The generation check for reuse is the second half; add it before deletion can be scripted.

## Marshalling and call cost

Every call across the boundary costs something: converting arguments, checking types, switching stacks (Lua's C API), or copying into linear memory (WebAssembly). Celes, de Figueiredo and Ierusalimschy, *Binding C/C++ Objects to Lua* (**checked**, the chapter in Game Programming Gems 6) describe the userdata and metatable approach and its costs.

Practical rules:

1. **Batch.** One call that takes 500 objects is cheaper than 500 calls. Give scripts bulk getters (positions of all objects in a query) and bulk setters.
2. **Typed fast paths.** Numbers and booleans cross cheaply; strings and tables cost allocation. Keep the hot API numeric.
3. **Cache within a tick.** A script that reads the same field ten times should read it once.
4. **Measure the crossing**, not the body: the cost of an empty call is the baseline for every binding.

## Typed scripting in Rust

For first-party code, the best binding is no binding: scripts are Rust types, and calls are direct function calls, with the type checker and the services declared in the script header (`weave-heart`, `D-37`–`D-41`). The cost is compile time and the lack of runtime reload.

## Documentation and tooling

Autocomplete for scripts comes from the same reflection data (the editor's autocomplete in `weaver-editor::code` already ranks engine API names; the next step is to feed it from the registry). Hover documentation from doc comments in the registry, and a generated API reference per release.

## What we take

1. Reflection as the single source for editor, format, undo, and bindings (already the registry; extend it to script names, types and doc strings).
2. Stable-ID handles with a generation counter, before scripts can delete objects.
3. Generated bindings from the registry in the build, not written by hand.
4. Bulk API design with a per-call overhead benchmark for each runtime.
