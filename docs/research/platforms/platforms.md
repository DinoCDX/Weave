# Platforms

The platforms WeaveEngineX targets, what each requires from the renderer and runtime, and what we know about each. Consoles are covered only at the level the public documentation allows; their developer agreements restrict detail.

## Desktop: Windows and Linux

### Windows

- **Graphics API.** Direct3D 12 is the native API; Vulkan runs on Windows where drivers provide it (*memory*). Our backend selection is DX12 on Windows (`D-80`, not yet run on hardware).
- **New features.** Work Graphs (DirectX, 2024; **checked** in `research/recent.md`) and mesh nodes (2024 preview, **checked**). Hardware support on the reference GPU is unlikely (`recent.md`).
- **Packaging and signing.** Authenticode for executables and installers (*memory*); MSIX or a plain installer.

### Linux

- **Graphics API.** Vulkan through the driver (Mesa for AMD and Intel, NVIDIA's proprietary driver for NVIDIA; *memory*). The development platform here.
- **Windowing.** Wayland and X11 through winit (`winit` is the windowing library the editor's earlier prototype used; *memory*); the renderer itself does not depend on the window system.
- **Distribution.** Flatpak (sandboxed, with portals for file access; *memory*) or AppImage (a single file; *memory*). Distribution through a repository is per distribution and not planned.

## Mobile: Android

- **Graphics API.** Vulkan on modern devices, OpenGL ES as fallback (*memory*).
- **GPU architecture.** Most mobile GPUs (Arm Mali, Qualcomm Adreno, Imagination PowerVR) are tile-based deferred renderers (TBDR): they shade and blend in on-chip tile memory and write each tile once (*memory*; the vendors' architecture guides). Consequences for us:
  - Render passes should load and store only what is needed; `loadOp` and `storeOp` matter for bandwidth.
  - Depth prepasses and extra full-screen passes cost bandwidth, the scarce resource on mobile.
  - Transparency and multi-pass effects are costlier than on immediate-mode desktop GPUs; WBOIT's two extra targets are a bandwidth cost to measure.
- **Thermal throttling.** Sustained load reduces clock speeds; benchmarks must run for minutes, not seconds (*memory*).
- **Packaging.** Android App Bundle (AAB) or APK, signed with a keystore (*memory*). The development device for emulator testing is in the user's device list (`topics/devices.md`, in their memory, not repeated here).
- **Rust on Android.** The NDK toolchain and `cargo-ndk` (*memory*). The renderer and the input and audio backends need an Android path; the editor does not run on Android.

## Web: WebGPU

- **Specification.** The W3C WebGPU specification (*memory*): a low-level GPU API for browsers, with a WGSL shading language. Our shaders are WGSL, so the shading side transfers.
- **Limits.** No threads without workers, no file system, and the browser's memory limits. The simulation must run in a worker to keep the frame rate.
- **wgpu** supports WebGPU as a target (*memory*), which is the path to try first.

## Consoles

Public documentation for PlayStation, Xbox, and Nintendo platforms is available only under developer agreements (*memory*). Three points we can state without those documents:

- Consoles impose strict rules on memory and on load times; the streaming and cooking plans (`assets/`, `scripting-and-tooling.md`) address them.
- Each console has its own graphics API and shader format; the renderer's backend layer is where that difference goes.
- Platform services (achievements, saves, accounts) are per console and are not researched here.

## Requirements matrix

| Requirement | Windows | Linux | Android | Web |
|---|---|---|---|---|
| Graphics API | DX12 (Vulkan) | Vulkan | Vulkan, GLES | WebGPU |
| Compute shaders | yes | yes | yes (Vulkan) | yes |
| Indirect draws | yes | yes | yes | yes (limited) |
| Hardware tessellation | yes | yes | mostly no | no |
| Work Graphs | DX12 hardware | no | no | no |
| Threads | yes | yes | yes | workers only |
| Shipping format | installer, MSIX | Flatpak, AppImage | AAB | web bundle |

## What we take

1. Backend selection by platform behind one renderer interface (already the design).
2. TBDR-aware render pass design from the start: load and store ops, few passes on mobile.
3. WGSL as the shader language, so WebGPU and the desktop path share shaders through wgpu.
4. Platform packaging and signing deferred until a build has run on each platform.
