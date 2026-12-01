# Templates, nested templates, and variants

## Vocabulary

- **Definition**: a template file (`.wobj`) that holds a subtree and its components. Also called a prefab or a packed scene.
- **Instance**: a placement of a definition in a scene or in another definition.
- **Override**: a recorded difference between an instance and its definition.
- **Variant**: a definition that is based on another definition and overrides a set of values. Its changes are overrides, so it stays linked to its base.
- **Nested definition**: a definition used inside another definition. Its instances are part of the outer definition's subtree.

## How Godot and Unity do it (memory, to check at implementation)

- **Godot**: a scene is a packed scene. A scene instanced into another scene keeps a link to its file; properties that differ from the scene's defaults are saved on the instance. Inherited scenes (a scene based on another) record the differences. Godot's `PackedScene::instantiate` builds the subtree (**checked**, `scene/resources/packed_scene.h`).
- **Unity**: a prefab asset, with prefab instances that store property overrides; nested prefabs; prefab variants that inherit from a base prefab (*memory*, Unity's prefab manual).

We take Godot's model for instancing and inheritance, and Unity's vocabulary for overrides and apply/revert, because those names are the ones users from Unity expect.

## Rules

1. **A definition is never changed by an instance.** An instance changes only its own overrides.
2. **Overrides key on stable local IDs** (`model.md`), never on names, so renames and reordering do not break them.
3. **A variant is a definition with a base.** It stores only its overrides and a reference to the base's content hash.
4. **Nested definitions are resolved recursively**, with the outer definition's overrides applied last. A depth limit (eight levels) prevents cycles; a cycle is an error at load time, reported with the chain of definitions.
5. **Apply** writes an instance's override into its definition (the definition changes, and every other instance sees it). **Revert** removes the override from an instance. Both are undoable edits; apply is refused when another instance would lose an override it depends on, with the list of affected instances shown.
6. **Propagation.** When a definition changes, instances without an override update on the next load or on an explicit refresh. The refresh is a single undoable action that lists the changed instances.

## Data

```rust
// Definition and instance records (sketch). Content hashes identify definitions across files.
struct Definition { hash: [u8; 32], base: Option<[u8; 32]>, objects: Vec<DefObject>, depth: u8 }
struct DefObject { local: LocalId, parent: Option<LocalId>, components: Vec<ComponentData> }
struct Instance { definition: [u8; 32], parent_in_outer: Option<LocalId>, overrides: Vec<Override> }
```

A variant's `base` is the hash of the definition it is based on. Resolving a variant means resolving its base first, then applying its overrides on top.

## Resolution

```rust
// Resolve one value of an instance (sketch): the innermost override wins.
fn resolve(stack: &[&Instance], defs: &Defs, t: LocalId, c: &str, f: &str) -> Value {
    for inst in stack.iter().rev() {
        if let Some(v) = inst.override_for(t, c, f) { return v.clone(); }
    }
    defs.base_value(t, c, f)
}
```

`stack` is the chain of instances from the scene down to the object being resolved. The innermost instance's overrides win. A resolved value is cached per instance and invalidated when any definition in its chain changes.

## Costs

- Resolution is one lookup per level of nesting per field read. With eight levels at most and a cache per instance, the cost is paid at load and on change, not per tick.
- A definition is stored once; an instance stores its overrides. A scene with 10,000 instances of one definition with five overrides each stores 50,000 overrides, not 10,000 copies of the subtree.

## Failure modes

- **Renamed local ID in the definition.** A local ID disappears: its overrides are reported and kept in the instance as orphaned, not dropped silently. The editor shows them and offers to remove them.
- **Definition deleted.** Instances keep their overrides and report "missing definition". The scene still loads with placeholder objects, one per instance, named after the definition hash.
- **Cycle.** Reported at load with the chain.

## Test plan

- Three-level nesting with overrides at each level: the innermost wins; removing the innermost override shows the next.
- Variant of a variant: the chain resolves; applying an override at the middle level changes the instances of the middle level only.
- Rename in a definition: overrides still apply (local IDs).
- Apply with an affected instance is refused and lists the instance.
- Cycle detection reports the chain, not a stack overflow.
- Orphaned overrides after a local ID is removed are kept and reported.
