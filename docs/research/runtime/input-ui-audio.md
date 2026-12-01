# Input, user interface, and audio

Three runtime systems that every playable game needs and that the engine does not have yet.

## Input

### Layers

1. **Device backends.** Read raw state from each device: keyboard, mouse, gamepads, touch. The platform APIs (Windows Raw Input and XInput or the Windows.Gaming.Input successors, Linux evdev and libinput, Android's input events, macOS HID; *memory* for the names). Gamepad support across platforms is usually a library: SDL's gamepad API (*memory*) and the Rust `gilrs` crate (*memory*), both maintained and widely used.
2. **Normalisation.** Map raw codes to stable logical names (a face button, the left stick), with dead zones and response curves applied once, here.
3. **Actions.** Gameplay asks for actions ("jump", "move"), not keys. An action map binds one or more inputs to each action, with modifiers (hold, tap), and can be changed at run time (rebinding).
4. **Context.** Maps are active per context (menu, gameplay, vehicle), so the same button can mean different things.

### Input latency and timing

The input system samples at the start of the frame and the simulation consumes the sampled state at a tick boundary (`research/core/loop-and-time.md`). Input latency has three parts: device latency (fixed by hardware), sampling and buffering (our frame), and rendering (display). Measure end-to-end latency with a high-speed camera or a light sensor on the reference machine, not by estimation.

Input buffering (accepting a press slightly before its action is allowed, for jumps and attacks) is a game-feel decision that belongs in the action layer with a stated window in frames (*memory*; standard in fighting and platform games).

Determinism: for lockstep, inputs are the replicated data (`research/core/networking.md`). Record them per tick, with the tick number, so replays use the same stream.

### Rebinding and accessibility

Remapping is one of the four most-complained-about accessibility issues (Game Accessibility Guidelines, **checked**; see `accessibility/accessibility-and-game-feel.md`). The action map is the place it is implemented once for every device.

### Plan

Device backend and action map first (keyboard and gamepad, via SDL or gilrs), with the input log per tick (for replays and tests), and a latency measurement on the reference machine.

## User interface

### Immediate or retained

- **Immediate mode** (Casey Muratori, *The Immediate-Mode GUI Paradigm*, 2005; *memory*): the UI is code run every frame, with no widget tree kept. Simple to write and to test; state is kept by ID. Dear ImGui is the common library (*memory*).
- **Retained mode**: a widget tree is kept and updated; layout, focus, and accessibility trees persist. Godot's UI (the editor, by our plan) is retained (*checked*: `editor.md`).

Our editor follows Godot, so its UI is retained. The in-game UI decision has two drivers: accessibility needs a retained tree (screen readers traverse a tree, *memory*), and a game HUD changes often and is simpler in immediate mode. A common answer is retained for menus and immediate for the HUD.

### Text rendering

- **Shaping**: converting characters to glyphs with the right advances and ligatures. HarfBuzz is the standard shaper (*memory*). Bidirectional text needs the Unicode bidi algorithm (*memory*).
- **Rasterisation**: glyph bitmaps at a fixed size, or signed distance fields that scale and stay sharp (Chris Green, *Improved Alpha-Tested Magnification for Vector Textures and Special Effects*, SIGGRAPH 2007, Valve; *memory* for the venue and title). SDF text is the standard for resolution-independent UI.
- **Layout**: line breaking (Unicode line-break rules), justification, and font fallback for missing glyphs (*memory*).

### Accessibility in the UI

A retained UI tree can expose its elements to the platform accessibility APIs (Microsoft UI Automation, Apple's accessibility APIs; *memory*). AccessKit is a Rust library that builds that tree for native UIs (*memory*; to verify its current state before use). Without a tree, the screen-reader requirement in the Xbox Accessibility Guidelines cannot be met (**checked**: the XAG are cited by Microsoft's developer resources).

### Plan

The menu layer is retained with a focus tree and a text system with SDF glyphs. The HUD is immediate. The UI tree is the single source for accessibility exposure.

## Audio

### The real-time thread

Covered in `research/core/audio.md`: the audio thread is separate, with a deadline, and communicates through a lock-free queue.

### Backends

- **cpal** (Rust, cross-platform output streams; *memory*): the low-level backend choice for Windows, Linux and macOS, with the platform APIs underneath (WASAPI, ALSA or PipeWire, CoreAudio).
- **Steam Audio** (Valve, free; *memory*): HRTF rendering, occlusion, and reverb, with an SDK for several engines. Its licence and integration need checking before adoption.
- **FMOD and Wwise** (commercial middleware; *memory*): event-based mixing, authoring tools, and wide platform support. Their licences are a business decision.
- **Opus** (codec; *memory*): voice chat and compressed streaming audio.

### Mixing graph

A graph of nodes (sources, effects, buses, and a master), processed per audio block. Each node has a fixed cost per block; the graph is topologically sorted once, when it changes. The audio block size (typically a few hundred samples) sets the latency. Effects that need state (reverb, delay) allocate once, outside the audio thread.

### Spatialisation and occlusion

Covered in `research/core/audio.md`. The engine computes the parameters (direction, distance, occlusion ray results); the audio backend renders them. Occlusion queries run on the simulation thread and send their results through the queue.

### Plan

Output through cpal, a mixing graph with buses, one spatial source type with distance attenuation and a binaural option from Steam Audio when licensed, and the tick-tagged event queue.

## What we take

1. Device backends behind a normalising layer, the action map on top, and an input log per tick for tests and replays.
2. A latency measurement on the reference machine before any tuning.
3. Retained UI for menus with a focus tree that doubles as the accessibility tree; SDF text; immediate mode for the HUD.
4. cpal for output; a mixing graph with buses; spatial parameters from the simulation.
