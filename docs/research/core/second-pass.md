# Second pass: areas partly researched

These areas were covered in outline in an earlier round. This pass fills the gaps the earlier documents named.

## Physics: broad phase in practice

Two broad-phase structures are used in production, and the choice depends on how many objects move.

- **Sweep and prune** (Baraff, 1992, *memory*): objects are sorted along one axis and only overlapping intervals are tested. Fast when most objects stay put and the axis is well chosen. Bullet and Box2D use variants (*memory*).
- **Dynamic AABB tree**: a BVH of object bounds, updated incrementally as objects move, with a fat margin so small motions do not change the tree. Box2D's dynamic tree, by Erin Catto, is the reference implementation (*memory*; in Box2D's source, the file `b2_dynamic_tree`, to be read before a port). The fat-AABB margin trades extra pair tests for fewer tree updates.

Rule for us: a dynamic AABB tree for moving objects, built on the same Morton-based construction for the bulk load (`research/core/data-and-memory.md`), with the margin as a tuned constant. Sweep and prune is an option for a scene that is mostly static.

## Animation: retargeting in practice

The goal of retargeting (moving a clip from one skeleton to another) is covered by Gleicher, *Retargetting Motion to New Characters*, Proceedings of ACM SIGGRAPH 98, pages 33–42, DOI 10.1145/280814.280820 (**checked**: the proceedings listing and the DOI record). Gleicher's method solves spacetime constraints over the whole motion, not frame by frame, and is scoped to characters with identical structure and different segment lengths; the paper then extends it to less similar characters (**checked**: the paper's abstract). The practical pipeline, from the rig-mapping practice of shipped engines:

1. **Map the bones** by role (hip, spine, arm, leg, hand, head) between source and target, with a name table per rig.
2. **Scale the bone lengths**: the source's root motion and foot positions scale by the ratio of leg lengths, so feet stay on the ground.
3. **Preserve foot contacts**: foot-plant frames are detected in the source clip and kept planted in the target with IK (`animation/kinematics-and-ik.md`).
4. **Retarget rotations in local space** with a rest-pose offset per bone, then re-check the end effectors.

Unreal's IK Retargeter (*memory*; described in Epic's animation documentation) follows these steps. The gap that remains is the automatic bone-role mapping, which is still usually manual.

## Editor: undo merge modes and the inspector

Godot's undo system groups edits into actions with three merge modes (`MERGE_DISABLE`, `MERGE_ENDS`, `MERGE_ALL`, **checked** in `core/object/undo_redo.h`). The design for our editor:

- A number-field drag is one action: the first change opens the action with `MERGE_ENDS`, and the drag's intermediate values merge into it until release.
- Text edits merge while the field has focus; committing on focus loss makes one action.
- A reparent, a duplicate and a delete are each one action regardless of the objects they touch.

The inspector mapping (property type to widget, commit on release) is in `editor.md`; the Godot inspector files are checked by path (`editor/inspector/editor_properties.cpp`). The remaining design question is which inspector widgets the component schema needs, which follows from the reflection registry (`bindings-and-reflection.md`).

## What this changes in the checklist

Each item below was an open research question. They are answered in outline here, and each becomes a checklist item for implementation.

- Broad phase: dynamic AABB tree for moving objects, with a tuned margin.
- Retargeting: spacetime constraints over the whole motion (Gleicher, checked), bone-role mapping, foot-contact preservation with IK; the automatic mapping is still open.
- Editor undo: merge modes for drags and text, one action per structural edit.
