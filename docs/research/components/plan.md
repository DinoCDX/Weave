# Components plan

The order of work, what each phase builds, its tests, and its exit criteria. Each phase is a checklist item and a decision record when it lands. Nothing in this plan changes the object model that exists today until phase 1, and phase 1 is a file-format change with a version bump.

## Phase 0: decisions (before any code)

1. Confirm the three terms (definition, instance, override) and the rule that a definition is never changed by an instance (`model.md`).
2. Confirm local IDs as the override key (`model.md`, `templates-and-variants.md`).
3. Confirm the base component's slots (`base-component.md`) and which are reserved.
4. Confirm the Godot-derived UI component set and its first eight controls (`ui-components.md`).

Exit: four decision records in `decisions.md`, each with its source.

## Phase 1: local IDs and the file format

- Local IDs assigned on save, stored in definition and scene files.
- Overrides keyed by `(local ID, component, field)`.
- Format version bump; a migration from the name-keyed overrides of the current format (the current format has no user files that matter; a migration test covers the sample files).
- Reserved components: `ComponentDef`, `Groups`.

Tests: the round trip, rename safety, reordering safety, and the migration of the existing sample files.
Exit: `weave-loom` round-trip tests pass with local IDs; the sample files regenerate under the new version.

## Phase 2: definitions and instances

- Save selected subtree as a definition (`weaver-editor`).
- Instance placement in a scene, with overrides on fields.
- Add and remove components on an instance (overrides with additions and removals, `model.md`).
- Scripts in definitions, with per-instance state (`model.md`).

Tests: the isolation test (definition change reaches instances without overrides only), the script-state test (100 ticks, two instances, separate state), and the add/remove undo test.
Exit: a button template is saved, placed twice, and each instance overrides its label; undo restores the scene bytes.

## Phase 3: groups

- The group table, persistence, and the object-to-groups index (`object-groups.md`).
- Queries, group calls deferred to the tick boundary.
- Editor: group chips, group filter in the hierarchy, select group.
- The scripting `Groups` service.

Tests: the determinism test, removal test, undo test, deferred-call test, and the 100,000-object scale test with its budget recorded in `benchmarks.md`.
Exit: the scale test passes with a recorded result; persistent memberships round-trip.

## Phase 4: the base component and its slots

- The base component as the default for a new object.
- Mesh and Material components as references to assets. Until the asset pipeline exists (`research/assets/`), these hold placeholder references and the "no mesh" report.
- Scripts moved from runtime attachments into the serialised `Scripts` slot.
- Audio component stub (stores clip and bus; no playback until the audio backend exists).

Tests: the new-object test (only reserved components), the add/remove undo test per slot, the script order round-trip, and the "no mesh" report once per object.
Exit: a new object is a base component; slots add and remove as undoable edits.

## Phase 5: UI controls

Taken from Godot, in the order `ui-components.md` gives:

1. `Control` base: anchors, offsets, minimum size, size flags, focus mode, focus tree, layout pass.
2. Containers: box, margin, panel, grid.
3. Display: label (single line), texture rect, progress bar.
4. Input: button, checkbox, slider, line edit (single line).
5. Scrolling: scroll container, item list, tree with virtualised rows.
6. Overlays: popup menu and tooltips in a top layer.
7. Tab container and option button.
8. Multi-line text edit and rich text label.

Each control has: a layout test against a reference for a fixed window size; a focus-order test; a signal test (the event is tick-tagged and recorded); and an accessibility test (the control appears in the focus tree with its name).
Exit per control: the tests pass; the control is in the editor's component list.

## Phase 6: nested definitions and variants

- Nested definitions with recursive resolution and the depth limit.
- Variants with a base hash.
- Apply and revert with the affected-instance check.
- Propagation refresh as one undoable action.

Tests: the three-level nesting test, the variant-of-variant test, the apply refusal test, the cycle test, and the orphaned-override test (`templates-and-variants.md`).
Exit: a variant of a variant resolves; apply and revert are undoable.

## Measurements

- Instance load time for 10,000 instances of one definition with five overrides each: recorded in `benchmarks.md` through `weave-bench`.
- Group member iteration for 100,000 objects in ten groups.
- Layout time for 500 controls in a typical menu, with minimum sizes cached and without.

## Dependencies

- Phase 1 needs no other phase.
- Phase 2 needs phase 1.
- Phase 3 needs phase 1 (persistence uses local IDs).
- Phase 4 needs phases 1 and 3, and for real meshes and materials the asset pipeline (`research/assets/`).
- Phase 5 needs phase 4 (the `Ui` slot) and the text stack (`research/runtime/input-ui-audio.md`).
- Phase 6 needs phases 2 and 1.

## What would change this plan

- A measured instance-resolution cost above the budget: flatten resolved values into the instance at load and drop the per-level lookup.
- A UI control that needs a feature the Godot model lacks (for example, a control with a different layout rule): add it as a documented exception, not a change to the base control.
- An asset pipeline that changes the mesh reference format: phase 4's placeholders are replaced, with a migration.
