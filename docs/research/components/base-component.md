# The base component

## Purpose

Every object in a scene shares a common base, so the editor, the renderer, the scripting layer and the UI all find the same things in the same place. The base component is the object that has them all, ready to be filled in. A new object starts as a base component, and any specialised component (a light, a UI button, a door) starts from it.

## Contents

| Slot | Kind | Holds | Status today |
|---|---|---|---|
| Identity | reserved | `Name`, `IdTag`, `ParentLink` | exists (`weave-heart`) |
| Transform | reserved | translation, rotation, scale | exists |
| Groups | component | set of group IDs (`object-groups.md`) | to build |
| Mesh | component | asset reference, LOD bias, shadow flags | to build; needs a mesh asset (none yet) |
| Material | component | asset reference, parameter overrides | to build; needs the material pipeline (`research/materials.md`) |
| Texture slots | part of Material | texture asset references | to build with the material pipeline |
| Scripts | attachments | script names, in order | exists as attachments; to move into a serialised component so scenes store them with the object |
| Audio | component | clip asset reference, bus, spatial flag | to build with the audio backend (`research/runtime/input-ui-audio.md`) |
| UI | component | a Control definition (`ui-components.md`) | to build |
| Children | structure | ordered child objects | exists |

The base component has no required slots. Empty slots cost nothing: a component is present only if it is added.

## Why this shape

- **Godot** builds the same things from node classes: `Node3D` (transform and children), `MeshInstance3D` (mesh and material slots), `Control` (UI), and scripts attached to any node (**checked**, `scene/main/node.cpp`, `scene/gui/control.h`). The base in Godot is `Node`, with `Node3D` and `Control` as its specialisations.
- **Unity** calls the base a GameObject with components (`MeshRenderer`, `AudioSource`, `MonoBehaviour`), where the GameObject has only transform and identity (*memory*, Unity's component reference).
- **Unreal** uses an Actor with components, similar to Unity (*memory*).

We take the Godot split between a base that is only identity and transform, and specialisations added as components. That keeps the reserved set small and the components optional.

## Mesh and material

A mesh is an asset (a cooked mesh, `research/assets/gltf-and-import.md`), not a copy in the scene. The `Mesh` component holds a reference by content hash and an optional override of LOD bias and shadow flags. A material is also an asset; the `Material` component holds the reference and parameter overrides, which are stored as overrides in the same way as component fields.

Until the mesh and material assets exist, an object with no mesh is drawn as the editor's placeholder cube (the current state). The placeholder must be a visible, explicit state, not a silent default: an object without a `Mesh` component reports "no mesh" in the Output dock once per object.

## Texture

A texture is an asset. Materials reference textures in named slots (base colour, normal, roughness-metallic, occlusion, emissive; `research/materials.md`, glTF names). Object-level texture overrides are material parameter overrides, not a separate component.

## Scripts in the base

Scripts are listed in the base component's `Scripts` slot. The order matters: scripts run in list order each tick, so the order is saved. Adding, removing and reordering a script is an undoable edit (`weaver-editor`).

## Audio

An `Audio` component holds a clip reference, a bus name (from the mixing graph, `research/runtime/input-ui-audio.md`), a volume, and a spatial flag. Playback is driven by events from the simulation (`research/core/audio.md`), so the component stores what to play, not when.

## The UI slot

A UI component is a Control tree (`ui-components.md`). The base holds a `Ui` component only when the object is part of the interface; a button is a base object with a `Ui` slot that holds a `Button` control.

## Editor behaviour

- **New object** creates a base component: identity and transform only.
- **Inspector** shows each present component as a section, and offers "Add component" with the list of types from the registry. Adding a component to a base object is one undoable edit.
- **Removing** a component is one undoable edit. Removing the transform or identity is refused (reserved).
- **Save as component** writes the selected subtree as a definition (`model.md`).

## Test plan

- A new object has exactly the reserved components and no others.
- Adding and removing each slot is undoable; the undo restores the bytes of the scene file.
- A script list round-trips in order.
- An object without a mesh reports once, not every tick.
