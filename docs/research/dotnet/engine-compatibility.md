# Engine C# surfaces and what a compatibility layer must map

## Unity (C#, Mono or IL2CPP)

Unity scripts derive from `MonoBehaviour`. Their lifecycle methods are `Awake`, `OnEnable`, `Start`, `FixedUpdate`, `Update`, `LateUpdate`, `OnDisable`, `OnDestroy`, and collision and trigger callbacks (*memory*, Unity's scripting reference). Objects are `GameObject`s with `Transform` components, and `GetComponent<T>()` finds components by type (*memory*). Serialised fields are public fields or `[SerializeField]` (*memory*). The lifecycle order and the fixed-update rate are documented by Unity.

Mapping for us: the lifecycle is already our model (`D-24`, `D-26` in `docs/decisions.md`: load, enable, ready, update, late update, disable, unload). `FixedUpdate` maps to the fixed tick (`research/core/loop-and-time.md`). `GetComponent<T>` maps to a registry lookup by component type. `SerializeField` maps to the reflection registry (`weave-loom`'s `SceneRegistry`).

## Godot (C#, .NET)

Godot 4 supports C# through .NET (*memory*, Godot's C# documentation). Nodes derive from `Node` and override `_Ready`, `_Process(double delta)`, `_PhysicsProcess(double delta)`, and `_ExitTree` (*memory*). Properties are exported with `[Export]` (*memory*). Signals are C# events (*memory*). The scene tree is the object model.

Mapping: `_PhysicsProcess` maps to the fixed tick; `_Process` maps to the variable-rate update, which we have not yet defined; `[Export]` maps to the reflection registry; signals map to our event queue (`research/core/networking.md` and the scripting plan).

## Unreal Engine

Unreal has no native C# scripting (**checked**: the community's threads and the FAQ of the UnrealSharp project say so; Epic's position is not an official statement we could verify here). The community plugin UnrealSharp (**checked**: MIT licence, Unreal Engine 5.3 and later, .NET 8 through 10, generated bindings from Unreal's reflection data, hot reload when the editor is not in play mode, debugging in Visual Studio and Rider) is the reference for a C# layer on Unreal. Its design points that transfer to us:

- **Bindings generated from reflection.** The C# API is produced from the engine's reflection data (the UnrealSharp FAQ says reflection is used for generating C# code and communicating with Unreal, and that it has the same restrictions as Blueprints).
- **Export a database.** The plugin exports the reflected types to a database, which the generator reads (**checked**, the plugin's console commands for the export).
- **Blueprint interop.** C# classes can be used from Blueprints and inherit from Blueprint classes (**checked**). The equivalent for us is the visual-scripting IR (`research/scripting/visual-scripting.md`).

## What a compatibility layer must map

| Concept | Unity | Godot | Unreal (UnrealSharp) | WeaveEngineX |
|---|---|---|---|---|
| Script base type | `MonoBehaviour` | `Node` | `AActor`-derived class | `ScriptComponent` (to name) |
| Lifecycle | Awake, Start, Update, FixedUpdate | _Ready, _Process, _PhysicsProcess | BeginPlay, Tick | load, enable, ready, update, late update |
| Object reference | `GameObject`, `Transform` | `Node` path | `UObject` pointer | `ObjectId` (stable) with generation |
| Find component | `GetComponent<T>` | `GetNode<T>` | `GetComponent` | registry lookup by type |
| Serialised field | `[SerializeField]` | `[Export]` | `UPROPERTY` | reflected field (`SceneRegistry`) |
| Event | C# event, UnityEvent | signal | delegate, multicast | queued event (tick-tagged) |
| Time | `Time.deltaTime` | `delta` | `DeltaSeconds` | tick counter; fixed `dt` |
| Random | `UnityEngine.Random` | `RandomNumberGenerator` | `FMath::RandRange` | seeded world generator (determinism) |

The table is the first draft of the API surface. Names are adjustable; the semantics (fixed time, stable handles, seeded randomness) are not, because they are what the networking and replay plans depend on.

## Where the differences hurt

- **Unity's `Update` runs at the display rate.** Scripts written against it expect variable time. Under our fixed-tick rule, the same script must read the tick's `dt`, which is constant. A migration note is needed, with a converter for `deltaTime` uses.
- **Godot's `_Process` and `_PhysicsProcess` are separate.** The same split exists in our plan; we would keep it.
- **Unity's `GameObject` is mutable and shared.** Stable handles with generation counters prevent dangling references after deletion; a migration must not assume a deleted object's reference stays valid.
- **Reflection-only APIs** (`GetComponent` by name, `SendMessage`) are slow and error-prone; the migration should map them to typed calls.

## What we take

1. Lifecycle names and order matching Unity and Godot where the semantics match, so the migration is mostly a rename.
2. The fixed-tick rule stated in the migration guide, with a converter for variable-time code.
3. Stable handles with generation counters as the object reference type, documented for migrants.
4. A generated API surface from the registry (UnrealSharp's approach), with the table above as the design target.
5. A test suite of migration examples: a Unity script, a Godot script, and an Unreal-style script, each ported and run to the same expected state.
