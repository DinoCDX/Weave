# UI components: the Godot set

## The decision

The UI components are taken from Godot's Control hierarchy: the same classes, the same layout model, the same focus and signal concepts, under our names where it helps. The reason is practical: Godot's controls have a decade of use, a documented layout system, and a clear split between layout containers and input controls. Our UI is retained (`research/runtime/input-ui-audio.md`), which is the model Godot uses, so the mapping is direct.

Godot is MIT-licensed. Behaviour and structure are taken; code is ported where it is clearly needed, with the licence notice kept (`docs/editor.md`).

## The hierarchy (checked)

Godot's classes, from the source files (**checked**: each file exists at the path shown in the repository):

- `Object` → `Node` (`scene/main/node.cpp`) → `CanvasItem` → `Control` (`scene/gui/control.cpp`, `scene/gui/control.h`).
- `Control` subclasses, the set we take, with their source files:
  - Containers: `Container` (`scene/gui/container.cpp`), `BoxContainer` with `HBoxContainer` and `VBoxContainer` (`scene/gui/box_container.cpp`), `GridContainer` (`scene/gui/grid_container.cpp`), `MarginContainer` (`scene/gui/margin_container.cpp`), `PanelContainer` (`scene/gui/panel_container.cpp`), `TabContainer` (`scene/gui/tab_container.cpp`), `ScrollContainer` (`scene/gui/scroll_container.cpp`).
  - Display: `Label` (`scene/gui/label.cpp`), `RichTextLabel` (`scene/gui/rich_text_label.cpp`), `TextureRect` (`scene/gui/texture_rect.cpp`), `ProgressBar` (`scene/gui/progress_bar.cpp`).
  - Input: `Button` (`scene/gui/button.cpp`), `CheckBox` (`scene/gui/check_box.cpp`), `OptionButton` (`scene/gui/option_button.cpp`), `LineEdit` (`scene/gui/line_edit.cpp`), `TextEdit` (`scene/gui/text_edit.cpp`), `Slider` (`scene/gui/slider.cpp`), `SpinBox` (`scene/gui/spin_box.cpp`).
  - Collections and menus: `Tree` (`scene/gui/tree.cpp`), `ItemList` (`scene/gui/item_list.cpp`), `PopupMenu` (`scene/gui/popup_menu.cpp`).

## Layout (checked)

Godot's `Control` has:

- **Anchors and offsets** per edge, with presets (`set_anchors_preset`, `LayoutPreset` in `scene/gui/control.h`): a control is placed relative to its parent's edges.
- **Size flags**: `SIZE_SHRINK_BEGIN`, `SIZE_EXPAND`, `SIZE_SHRINK_CENTER`, `SIZE_SHRINK_END`, `SIZE_FILL`, and their combinations, which say how a child takes its share of a container (`scene/gui/control.h`).
- **Minimum size**: a control reports its minimum; a container never shrinks a child below it.
- **Containers** arrange children and use the size flags and minimum sizes to lay them out.

We take the same model. Our layout pass runs once per frame, on the UI tree, after the simulation tick (`research/core/loop-and-time.md`), and is deterministic from the tree and the window size.

## Focus and input

Godot's `Control` has a focus mode (`FOCUS_NONE`, `FOCUS_CLICK`, `FOCUS_ALL`, `scene/gui/control.h`). Keyboard and gamepad navigation moves focus through the focusable controls in tree order, with explicit neighbour overrides. We take this as the focus tree: it is also the accessibility tree (`research/accessibility/accessibility-and-game-feel.md`).

## Signals

Checked in the source: `BaseButton` (`scene/gui/base_button.cpp`, which `Button` derives from) declares `pressed`, `button_up`, `button_down` and `toggled`; `LineEdit` (`scene/gui/line_edit.cpp`) declares `text_changed`, `text_change_rejected`, `text_submitted` and `editing_toggled`; `Range` (`scene/gui/range.h`, the base of `Slider` and `SpinBox`) declares `value_changed` and `changed` (`scene/gui/range.cpp`). We use queued, tick-tagged events with the same names, so a connection can be recorded in a file and replayed (`model.md`).

## Themes

Godot styles controls through a `Theme` resource: named styleboxes, colours, fonts and constants per control type (`editor/themes/editor_theme_manager.cpp` is the editor's theme, checked in `editor.md`). We take the theme as a resource: a style is a named set of values looked up by control type, overridable per control. Contrast checks (`accessibility`) run against the theme.

## Text

Labels and fields use the SDF text system (`research/runtime/input-ui-audio.md`) with shaping through HarfBuzz and the bidi and line-break rules (`research/runtime/saves-and-localisation.md`). Godot's `Label` and `RichTextLabel` set the expectation for word wrap and alignment.

## Mapping to our retained UI

| Godot | WeaveEngineX | Notes |
|---|---|---|
| `Node` + `Control` | `Ui` component on a base object | the UI tree is part of the object tree |
| `Container` family | layout components with size flags | same flags, same minimum sizes |
| `Button`, `CheckBox` | input components with focus and `pressed` | focus tree is the accessibility tree |
| `LineEdit`, `TextEdit` | text input components | IME and clipboard are platform services |
| `Tree`, `ItemList` | collection components with virtualised rows | needed for long lists |
| `PopupMenu` | overlay component | placed in a top layer, not clipped by parents |
| `Theme` | theme resource | per-control-type styles |
| signals | tick-tagged events | replayable, recordable |

## What we take first

In order, each with its tests:

1. `Control` base: anchors, offsets, minimum size, size flags, focus mode, the focus tree, and the layout pass.
2. Containers: `VBoxContainer`, `HBoxContainer`, `MarginContainer`, `PanelContainer`, `GridContainer`. Tests: a fixed layout for a fixed window size compared to a reference.
3. Display: `Label` (single-line first), `TextureRect`, `ProgressBar`.
4. Input: `Button`, `CheckBox`, `Slider`, `LineEdit` (single-line).
5. Scrolling: `ScrollContainer`, then `ItemList` and `Tree` with virtualised rows.
6. Overlays: `PopupMenu` and tooltips in a top layer.
7. `TabContainer` and `OptionButton`, which depend on the popup layer.
8. `TextEdit` (multi-line) and `RichTextLabel` last; both need the full text stack.

## Costs

Layout is a tree walk with a minimum-size computation per node; it is cheap for hundreds of controls and needs caching for thousands (cache minimum sizes, recompute only on change). Text layout is the expensive part; cache shaped runs per string and font size.

## What we do not take

Godot's editor-only controls (its inspector and dock widgets) are taken with the editor port (`editor.md`), not as game components. Godot's `Control` drawing code (`draw()` overrides with `CanvasItem` drawing commands) is replaced by our renderer's UI pass; the drawing API is the one thing that is not ported.
