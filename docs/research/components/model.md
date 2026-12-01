# The component model

## What we have

The engine has three kinds of object data today, and the design has to fit them without breaking them.

- **Objects** have a stable ID, a name, a parent, and a transform (`weave-heart`). Their identity is the `ObjectId`, unique within a world and never reused in a session.
- **Components** are typed data attached to an object (`#[derive(Component)]`, with a schema name and hash, `weave-macros`, `weave-loom`'s `SceneRegistry`). Reserved components (`Name`, `Transform`, `IdTag`, `ParentLink`) cannot be replaced through the generic API (`D-53`).
- **Scripts** are named behaviour attached to an object (`attach_modular`, detachable, `D-29` to `D-35`). Their attachments are recorded by name in the scene.

Files: a scene (`.wsc`) holds objects; an object file (`.wobj`) holds one object and its subtree. Overrides (`weave-loom`, `D-S16`, `D-S18`) change field values of an instance and cannot yet add or remove components.

## What the user asked for

A component is a prebuilt object: a UI component is a UI object; a mesh component is a mesh object; a base component is an object that already has the common parts (transform, mesh slot, material slot, scripts, audio, UI slot), and anything can be added to it. Components can be dropped into a scene or into another component.

This is Godot's model (a scene is a tree of nodes, and a packed scene is a reusable subtree, `PackedScene::instantiate`, **checked**), Unity's prefab model, and Unreal's Blueprint component model. We take the shape from Godot and the vocabulary from the others.

## The model

Three terms, kept distinct:

- **Component type**: a schema, a set of typed fields. Example: `Speed { value: f64 }`. Defined in code (`derive`) and registered in the `SceneRegistry`.
- **Component definition** (a prefab, "template"): an object file (`.wobj`) that holds a subtree of objects with components. Its root carries a `ComponentDef` marker with a name and a version. Example: a button template is a `Panel` object with a `Label` child and a `Button` component on the panel.
- **Component instance**: a placement of a definition in a scene or in another definition. It records the definition's content hash, its local ID, and its overrides.

Rule: a definition is never changed by an instance. An instance changes only its own overrides. This keeps undo, saves and asset updates predictable.

## Stable local IDs

Overrides must survive renames and reordering inside a definition. Keying overrides by object name (`weave-loom`'s current `Override { path, component, fields }`) breaks when a child is renamed. Each object in a definition gets a local ID, stored in the file and unique within it. Overrides key on `(local ID, component, field)`. The current name-keyed overrides are migrated when the schema version changes (`D-S19`, format version bump).

```rust
// Local IDs are assigned once, stored in the definition, and never reused inside it.
struct LocalId(u32);
struct Override { target: LocalId, component: ComponentName, field: FieldName, value: Value }
// An instance's effective value = the override if present, else the definition's value.
fn effective(def: &Definition, inst: &Instance, t: LocalId, c: &str, f: &str) -> Value {
    inst.overrides.get(&(t, c, f)).cloned().unwrap_or_else(|| def.value(t, c, f))
}
```

## Adding and removing components on instances

The current override system changes fields only (`D-S18`). A component added to an instance must be recorded as an addition (`Add { target, component, values }`), and a removal as a removal marker, so the definition's own components can be hidden on one instance without editing the definition. Both are overrides in the same table.

## Scripts on components

A script attached to a definition is part of the definition. An instance inherits it. An instance may add or detach scripts, recorded as overrides. Script state lives on the instance, not in the definition, so two instances of one definition never share state.

## Events between components

A component can emit a named event (a button's `pressed`, a slider's `changed`) and another object can connect to it. Godot calls these signals; the names are checked in its source (`scene/gui/base_button.cpp`, `scene/gui/line_edit.cpp`, `scene/gui/range.cpp`). Ours are queued events tagged with the tick (`research/core/networking.md`, `research/scripting/`), so connections are replayable. A connection is recorded in the definition or instance file by the stable local IDs of the two ends.

## Relationship to the existing code

- `ObjectId` stays the runtime identity. Local IDs are a file-level identity used for overrides; the loader maps local IDs to runtime `ObjectId`s when it instantiates a definition.
- `SceneRegistry` gains a `ComponentDef` reserved component and the `Group` and `Ui` component types (see `base-component.md`, `object-groups.md`).
- `weave-loom`'s override table changes key from name to local ID, under a new format version.
- The editor's "save as component" writes a definition from a selected subtree (`weaver-editor`'s `save_object_to` already writes a subtree).

## Costs and limits

- An instance costs one hash lookup per overridden field during instantiation, and nothing per tick after that.
- A definition used in N instances is stored once. A file of N instances stores only overrides.
- Nested definitions multiply lookups by depth. Keep a cache of resolved values per instance, rebuilt when the definition changes.

## Test plan

- Round trip: a definition with three levels and instances with overrides saves and loads to identical bytes.
- Rename safety: rename a child in the definition; an instance's overrides on that child still apply.
- Reordering safety: reorder children; overrides still apply.
- Isolation: change a definition field; instances without an override change, instances with one do not.
- Scripts: two instances of one definition keep separate script state after 100 ticks.
