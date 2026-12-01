# Object groups

## What a group is

A group is a named set of objects. An object can belong to any number of groups. Groups answer questions the object tree cannot: "all doors", "every enemy spawner", "everything that should be saved", "the things the player can interact with". They are the tag system of other engines.

## What Godot does (checked)

Godot's `Node` has `add_to_group(name, persistent)`, `is_in_group(name)` and `get_groups()` (`scene/main/node.h`, **checked**). The `persistent` flag means the membership is saved with the scene; a non-persistent group membership is runtime only. `SceneTree` keeps the group index: `add_to_group` registers the node in the tree's group map (`scene/main/node.cpp` and `scene/main/scene_tree.cpp`, **checked**), and `SceneTree` queries it with `get_nodes_in_group` and calls methods on a whole group with `call_group` (`scene/main/scene_tree.cpp`, **checked**; the calls take flags for deferred execution).

What we take from this: membership is cheap to set and query, the persistent flag separates saved membership from runtime membership, and group calls are a way to address many objects at once.

## Other engines (memory)

- **Unity** uses tags (one tag per object, from an editor list) and layers (one layer per object, for physics and camera culling). Both are per-object and are queried with `GameObject.FindWithTag` and layer masks (*memory*, Unity's manual).
- **Unreal** uses actor tags (a list of names per actor) and component tags, queried with `ActorHasTag` and `GetAllActorsWithTag` (*memory*, Unreal's documentation).

Unity's layers and Unreal's collision channels are physics and rendering concerns. We keep them separate from groups: a layer is a bit mask used by the physics and render queries; a group is a set.

## Our design

### Data

Membership is data in the world, keyed by a group name interned once per world:

```rust
// A group table owned by the world. Members are kept in ObjectId order, so iteration is deterministic.
struct Groups {
    names: Vec<Arc<str>>,                       // index is the GroupId
    members: Vec<BTreeSet<ObjectId>>,           // members per group, ordered by ObjectId
    persistent: Vec<bool>,                      // saved with the scene when true
}
struct GroupId(u32);
```

Two indexes make queries cheap in both directions: group to members (the table above) and object to groups (a per-object list, updated with the membership). An object removed from the world leaves every group it was in, in one pass.

### Rules

1. **Determinism.** Members iterate in `ObjectId` order. Group calls run in that order. The tick's group operations are part of the simulation state and enter the state hash (`research/core/loop-and-time.md`).
2. **Persistence.** A persistent group membership is written into the scene file's group table; a runtime membership is not. Loading a scene restores persistent memberships by stable local ID (`model.md`), so a definition's groups survive instancing.
3. **Instances.** A definition's group memberships are part of the definition. An instance can add or remove its own memberships, recorded as overrides, the same way as components (`templates-and-variants.md`).
4. **Undo.** Adding or removing membership is an undoable edit, one per action.
5. **Group calls.** A call to a group is queued and applied at the tick boundary, like other structural changes (`D-24`, `D-26`). A group call does not change membership while it runs.
6. **Names.** Group names are case-sensitive, length-limited, and unique in the world. Renaming a group is one edit that changes the name table, not the members.

### Queries

```rust
// Query API (sketch). All results are in ObjectId order.
fn members(&self, g: GroupId) -> impl Iterator<Item = ObjectId> + '_;
fn groups_of(&self, o: ObjectId) -> &[GroupId];
fn first_in(&self, g: GroupId) -> Option<ObjectId>;
```

A query that needs a group and a component (every door that is open) is a join: iterate the smaller of the two sets and test the other. The world already stores components by archetype (`hecs`, `research/core/data-and-memory.md`), so the join is a loop over group members with component lookups.

### Physics and rendering are not groups

A collision layer or a render layer is a bit mask on the object, read by the physics broad phase and the renderer's culling. It is per-object, small, and fast to test. We keep it as a component (`CollisionLayer`, `RenderLayer`), not as a group, because the broad phase and the culling need the mask, not a set.

### Editor

- The inspector shows an object's groups as chips, with "add group" from the list of names in the world.
- The hierarchy can filter by group (the search field in `editor.md` takes a group prefix).
- A "Select group" command selects every member; the selection is a set, the same structure the editor already uses.

### Scripts

Scripts address groups through the services they declare (`D-37` to `D-41`): a `Groups` service with `members(name)` and `call(name, method)`. Scripts never hold a reference to a member; they hold the group name and resolve it each tick, so membership changes are safe.

## What this adds to the file format

- A group table in the scene and object files: names, and persistent memberships by local ID.
- A format version bump with the component and override changes (`model.md`).
- A reserved `Groups` component for the per-object list, so the base component has it (`base-component.md`).

## Test plan

- Membership round trip: a scene with persistent and runtime groups saves and loads; only persistent memberships appear in the file.
- Determinism: the same group operations in two orders give the same member order.
- Removal: removing an object removes it from every group, and no group keeps a dangling ID.
- Undo: add and remove membership and undo each, restoring the file bytes.
- Group call deferral: a call made inside a group call does not run in the same tick.
- Scale: 100,000 objects in ten groups; a member iteration of each group within the budget set in `plan.md`.
