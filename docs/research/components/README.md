# Components

What a component is in WeaveEngineX, how it is built and instantiated, the base component every object shares, the UI component set (taken from Godot), object groups, and the plan to build them.

| Document | Covers |
|---|---|
| `model.md` | Components as typed data, prefabs as reusable components, instances, overrides, stable local IDs, and how this fits the existing object model |
| `base-component.md` | The base component: transform, identity, mesh, material and texture slots, scripts, audio, UI slot, children |
| `ui-components.md` | The UI component set taken from Godot's Control hierarchy: the base control, layout containers, input controls, and how they map to our retained UI |
| `object-groups.md` | Groups (tags) for objects: membership, persistence, queries, group events, and how Godot, Unity and Unreal do it |
| `templates-and-variants.md` | Nested templates, variants, override tracking, apply and revert, and propagation rules |
| `plan.md` | The phases, what each builds, its tests, and the exit criteria |

Status keys: **checked** (confirmed in a source file or documentation), **memory**, **secondary**. Godot paths were confirmed by fetching the files from the Godot repository.
