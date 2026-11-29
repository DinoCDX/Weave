# Editor plan

## Decision

The editor is built from Godot Engine's C++ editor, copied and edited. We do not rebuild an editor from scratch, and we do not port all of Godot to Rust. We take the editor, remove what we do not need, and port the modules where our data model differs.

Godot Engine is MIT-licensed (copyright Juan Linietsky, Ariel Manzur and the Godot Engine contributors; see `assets/godot/LICENSE-GODOT.txt` once the source is imported). Every copied or ported file keeps its original copyright notice in its header, with a line naming the source path and the commit it came from.

Why this route: a usable editor (docks, undo, inspector, script editor, viewport tools, file system, settings, theming) is years of work. Godot has it, tested by a large user base, under a permissive licence. What we have written so far in egui was not Godot-like and has been removed.

## What we keep from Godot

- Layout: top menu bar, mode buttons, Scene dock with its toolbar, FileSystem dock, Inspector with property rows and category headers, bottom Output and Debugger dock, status footer.
- Viewport: tool buttons (select, move, rotate, scale, snap) and the view menu, placed as Godot places them.
- Theme: Godot's default dark preset (base colour 0.161, accent 0.337 / 0.62 / 1.0, contrast 0.3), icons, and font (Open Sans, OFL).
- Workflows: scene tabs, script tabs in the script editor, undo and redo, keyboard shortcuts.

## What we remove

- 2D editor, AssetLib, export, templates for web and Android, the Godot build system.
- GDScript: its language server, debugger protocol, and VM. Our scripts are Rust.
- Godot's own scene runtime. We use `weave-heart` instead.
- Features that are Godot-specific and unused, to be decided by listing each module when it is imported.

## What we port (not copy)

Each port changes the data model from Godot's `Node` and `Object` to our `ObjectWorld`, `ObjectHandle`, and components. Candidate modules, in order:

1. **Undo and redo** (`core/object/undo_redo.h` and `.cpp` in Godot, checked). Godot groups edits with `create_action` and `commit_action`, and has three merge modes (`MERGE_DISABLE`, `MERGE_ENDS`, `MERGE_ALL`) so that a drag of a number field becomes one undo step. Our `Document` already implements undoable edits and is tested byte-for-byte; the merge modes are what it lacks.
2. **Inspector property rules** (`editor/docks/inspector_dock.cpp`, `editor/inspector/editor_inspector.cpp`, `editor/inspector/editor_properties.cpp`, checked). Port the mapping from property type to widget, and the commit-on-release behaviour for number fields.
3. **Scene tree operations** (`editor/docks/scene_tree_dock.cpp`, `editor/scene/scene_tree_editor.cpp`, checked). Reparent, duplicate, rename, and delete, including the rules for names and sibling order.
4. **Script editor** (`editor/script/script_editor_plugin.cpp` and `.h`, `scene/gui/code_edit.h`, checked). Port code completion ranking, the tabs, and the find and replace behaviour. Keep our Rust tokeniser (`weaver-editor::code`) for highlighting until Godot's highlighter is compared on the same input.
5. **Transform gizmos** (the 3D editor plugin under `editor/plugins/`; the exact file name must be found at import, since the one we guessed does not exist). Port the maths: how a drag is converted to a translation, rotation, or scale along an axis or plane, and the snap behaviour.
6. **Resource import settings** (`editor/import/`). Needed for materials and textures in the material phase. Not yet checked at a file level.

The FileSystem dock is `editor/docks/filesystem_dock.cpp` (checked). Godot's clustered forward renderer, which we are comparing with our own clustered path, is `servers/rendering/renderer_rd/forward_clustered/render_forward_clustered.cpp` (checked).

Each port is recorded in `decisions.md` with its source path and the date.

## How the port is organised

- `vendor/godot/` holds the imported Godot source at a pinned commit, with its licence. Nothing in it is built by default.
- `editor/` (new crate, or directory, to be decided at import) holds the ported and edited code.
- A file that is copied unchanged keeps its header. A file that is edited keeps its header and gets a comment naming what changed.

## First steps

1. Pin a Godot commit. Import the editor directories needed for the layout and docks.
2. Build the editor shell with stubs for scene data, showing the Godot layout with our object tree.
3. Connect the Scene dock to `weaver-editor::Document`.
4. Connect the Inspector to components through the registry.
5. Connect the viewport to the renderer's offscreen output.
6. Port undo merge rules (1), then the script editor (4).

## Open questions

- Whether to keep Godot's C++ build as a dependency (a separate build of the editor binary) or build the ported editor in Rust with Godot's UI as a reference. The second is what the port implies; the first would keep the editor in C++ indefinitely.
- How the editor talks to the Rust engine: in-process (the editor links `weave-heart`) or out-of-process. In-process is simpler and is the current assumption.
