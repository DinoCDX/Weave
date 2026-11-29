# Hosting .NET from a native engine

## What a host does

A host starts the runtime (the JIT, the garbage collector, the type system) and calls managed code. Most .NET applications never see this, because the SDK builds a default host (the `dotnet` executable or an app host). An engine that embeds .NET is a custom host.

## The supported API (checked)

Microsoft's tutorial *Write a custom .NET host to control the .NET runtime from your native code* (**checked**, the tutorial text in several languages) describes the path for .NET Core 3.0 and later:

1. Locate the host library with `get_hostfxr_path` from the `nethost` library.
2. Load `hostfxr` and get its exports, notably `hostfxr_initialize_for_runtime_config` and `hostfxr_get_runtime_delegate`.
3. Initialise the runtime from a runtime configuration file (`*.runtimeconfig.json`) for the managed component.
4. Get the runtime delegate `load_assembly_and_get_function_pointer`.
5. Call it with the assembly path, the type name, and the method name, to get a function pointer to a static managed method.
6. Call the managed method through that pointer, and close the host context.

The older `coreclrhost.h` API is obsolete for .NET Core 3.0 and later (**checked**: the tutorial says so).

Sketch in Rust (the shape of the calls; the FFI declarations are omitted):

```rust
// Host sequence for .NET 8+, following Microsoft's custom host tutorial (sketch).
let hostfxr = load_hostfxr(get_hostfxr_path()?)?;          // nethost + hostfxr exports
let ctx = hostfxr.initialize_for_runtime_config("game.runtimeconfig.json")?;
let load = ctx.get_delegate::<LoadAssemblyFn>()?;          // load_assembly_and_get_function_pointer
let tick: TickFn = load("Game.Scripts.dll", "Game.Scripts.Entry, Game.Scripts", "Tick")?;
tick(frame_context_ptr);                                    // managed code runs here
```

## Constraints (checked)

- **Framework-dependent deployments only.** The `nethost` and `hostfxr` APIs support only framework-dependent deployments; self-contained deployments are treated as stand-alone executables (**checked**, the tutorial's note). A shipped game would therefore need the .NET runtime installed or bundled as a framework-dependent package; a self-contained package needs a different path (below).
- **One runtime per process.** Only one runtime loads in a process. If the runtime is already loaded, `hostfxr_initialize_for_runtime_config` checks compatibility and uses the existing runtime, or fails (**checked**).
- **Windows and Linux paths** differ in the library names (`hostfxr.dll` and `libhostfxr.so`); the tutorial covers both (*memory* for the Linux specifics).

## Alternatives

- **Native AOT.** .NET can compile managed code ahead of time to a native library, with no JIT and no runtime installation (*memory*, the .NET NativeAOT documentation). Restrictions apply: reflection is limited to what the trimmer keeps, dynamic code generation is not available, and the set of libraries that work is smaller. This matters for shipping, and for the platforms that forbid JIT (*memory*).
- **Mono.** The runtime Unity uses for C# scripting in its default backend, with IL2CPP for AOT builds (*memory*, Unity's scripting documentation). Its embedding API is older and different from `hostfxr`; a migration tool would talk to Unity's own runtime, not to ours.
- **Community Rust bindings.** Crates such as `netcorehost` wrap `nethost` and `hostfxr` (*memory*; names and versions to verify before use).

## What we take

1. Use the supported `hostfxr` path, not the obsolete `coreclrhost.h` API.
2. Start with framework-dependent hosting for development, which covers the editor's iteration needs.
3. Evaluate NativeAOT for shipping, because it removes the runtime-installation requirement and the JIT restriction at the cost of reflection limits. The evaluation is a benchmark and a compatibility test on our three target scripts (`plan.md`).
4. One runtime per process: the scripting host owns it, and editor and game share it.
