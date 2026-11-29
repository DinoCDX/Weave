# C# and .NET scripting

The planned second scripting layer for C#, to make it easier to move from Unity or Godot, and a route for teams that prefer C# over Lua or WebAssembly. This folder covers how a Rust engine hosts .NET, what the Unity, Godot, and Unreal C# surfaces look like, what the runtime design must handle, and the plan.

| Document | Covers |
|---|---|
| `hosting.md` | How a native process starts the .NET runtime and calls managed code (checked against Microsoft's documentation); deployment constraints |
| `engine-compatibility.md` | The C# surfaces of Unity, Godot, and Unreal (with the community C# plugin for Unreal), and what a compatibility layer must map |
| `runtime-design.md` | Object handles, garbage collection, interop cost, hot reload, sandboxing, determinism, native AOT |
| `plan.md` | What we take, in order, and the measurements that decide each step |

Status keys: **checked**, **memory**, **secondary**. Bibliography in `../sources.md`.
