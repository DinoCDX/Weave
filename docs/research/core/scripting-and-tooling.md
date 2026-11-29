# Scripting, serialisation, assets, streaming, and frame graphs

## Scripting

Our scripts are Rust types registered at compile time (`plan.md`, non-goals). The engine-level question is still open for gameplay code that must change without a recompile: a script VM or a hot-reloaded native library.

- **Embedded VM.** Lua is the long-running choice (Ierusalimschy, de Figueiredo, Celes, *The Implementation of Lua*, 2005, *memory*). Its strengths are small size and simple embedding; its costs are dynamic typing and GC pauses under load.
- **Hot reloaded native code.** Reload a dynamic library at a frame boundary, keeping state in the world rather than in the library. Our shader hot reload (`weave-eye`) is the same pattern for shaders.
- **Typed scripts.** Scripts whose types are checked at registration (`weave-heart`'s services and derive macro). This is the strongest option for us, because the checks happen before the code runs.

Rule: scripts never hold references into world storage across ticks. They refer to objects by stable ID, so reloads and undo cannot leave dangling references.

## Reflection and serialisation

A reflected type exposes its fields by name, type, and default. The editor's inspector, the scene format, and undo all read the same description. Our registry (`weave-loom`'s `SceneRegistry`, with schema names and hashes) is that description.

Versioning: a schema hash changes whenever a component's field set changes; loads of a different schema are refused with the names of the changed fields (`weave-loom`, tested). Migrations (reading an old version and converting) are not built. Unreal's and Unity's serialised asset formats both solve this with version numbers plus per-field conversion (*memory*).

## Asset pipelines

- **Import, then cook.** Source assets (glTF, PNG, WAV) are imported into an engine format with settings stored beside them. The engine loads only the cooked format. Godot's import system is the reference (its directory is named in `editor.md`; the file-level check is still to do).
- **Content addressing.** Assets identified by a hash of their content, so a changed asset gets a new ID and caches stay valid.
- **Dependencies.** A material depends on textures; a scene depends on materials and meshes. Loading a scene must load its dependencies first, and unloading must not free something still used. Reference counting or a generation-indexed handle table does this (*memory*).

## Streaming

Loading world data while the player plays.

- **Cells or chunks.** The world is divided into cells; cells near the player load, far cells unload. Minecraft's chunk design (*memory*) and most open worlds use this.
- **Asynchronous IO.** Reads run on IO threads; decompression on worker threads; the main thread only links finished data. Microsoft DirectStorage (Windows, GPU decompression; *memory*, to verify the current API name and support) moves decompression to the GPU.
- **Budgets.** A streaming system has a per-frame byte and time budget; over budget, loads are deferred rather than hitching the frame.

## Frame graphs and render graphs

Passes declare the resources they read and write. The graph then orders passes, culls passes whose outputs are unused, aliases transient memory, and inserts barriers. Yuriy O'Donnell, *FrameGraph: Extensible Rendering Architecture in Frostbite*, GDC 2017 (*memory*) is the reference. Our render graph (`weave-eye/src/graph.rs`) validates reads and writes and reports per-pass timing, which covers ordering and validation; transient memory aliasing is not built.

## Where we stand

- Scripts: Rust types, registered; no VM and no hot reload of gameplay code.
- Serialisation and schema hashes: built and tested (`weave-loom`).
- Migrations: not built.
- Asset pipeline: not built. Test models are downloaded and loaded directly (`docs/models.md`).
- Streaming: not built. The scene is loaded whole.
- Render graph: built; frame-graph aliasing: not built.

## What we take

1. Stable-ID references everywhere scripts and editors touch objects (already the rule).
2. Schema migrations with version numbers and per-field conversion, before the first public format.
3. An asset import step with cooked output and content hashes, before materials (`research/materials.md`).
4. Cell-based streaming for worlds larger than memory, after the asset pipeline. Budgets from the start.
5. Transient-resource aliasing in the render graph once the number of passes grows.
