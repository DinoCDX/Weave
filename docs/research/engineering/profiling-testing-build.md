# Profiling, testing, and building

Three engineering disciplines that every other decision depends on. Each lists what we have and what to add.

## Profiling and diagnostics

### What to measure

- **CPU frame time** per system (heart tick, physics, animation, scripts, render submission), with a budget per system (`scripting-and-tooling.md`, `animation/crowds-and-lod.md`).
- **GPU time per pass**, from timestamp queries. We have this (`D-96`, `D-97`, per-pass GPU timing in `weave-eye`).
- **Memory**: allocations per tick, peak resident memory, GPU memory per resource type.
- **Input and presentation latency** (`input-ui-audio.md`).

### Tools

- **Tracy** (Bartosz Taudul, open source; *memory*): a real-time frame profiler with CPU zones, GPU zones, memory tracking, and allocation tracing. Designed for games; low overhead when zones are disabled.
- **RenderDoc** (open source; *memory*): frame capture and replay for graphics debugging; shows every draw, resource, and pipeline state.
- **PIX** (Windows; *memory*) and **Nsight Graphics** (NVIDIA; *memory*): GPU profilers with hardware counters. Nsight on the GTX 1050 gives the hardware view the GPU timestamps cannot.
- **perf** and **VTune** (Linux and Intel; *memory*) for CPU sampling profiles.

### Rules

1. Profile before optimising, on the reference machine, with the same scene every time. A profile is recorded with its command and hardware (`docs/benchmarks.md`).
2. Zones are compiled in and cheap when off: a release build keeps the zone macros with a compile-time switch.
3. Budget overruns are reported in the editor's Output dock (`research/dotnet/runtime-design.md` describes the same pattern for managed code).

### Plan

Tracy zones for the heart tick, the render graph passes and the script calls; RenderDoc captures for the test scenes; a fixed profiling scene with a recorded command.

## Testing

### What we have

- Unit tests across the crates (233 passing in the workspace).
- Property-style tests for the object model (the 40-seed model test in `weave-heart`).
- Round-trip tests for the file formats, corruption tests (`weave-loom`), and a determinism test for overrides.
- Clippy with warnings as errors on all targets.

### What to add

- **Property-based testing** (`proptest` or `quickcheck` in Rust; *memory*): generate random object trees, edits, and undo sequences, and check invariants (stable IDs, undo restores bytes, the revision moves). The editor's undo correctness is the first target.
- **Fuzzing** (`cargo-fuzz`, libFuzzer; *memory*): the file readers (`weave-loom`) and the glTF importer (`assets/gltf-and-import.md`) take untrusted input. Fuzz them continuously in CI.
- **Golden tests** (snapshot testing, the `insta` crate; *memory*): the cooked asset output, the shader compilation output, and the serialised scenes. A change shows as a reviewable diff.
- **Image tests** for rendering: fixed camera, fixed seed, a reference image per test, and a tolerance metric (SSIM or a per-pixel error with a threshold; *memory*). Used for the shadow, transparency, and TAA comparisons already planned (`graphics/`).
- **Determinism tests**: run the simulation twice from the same save and inputs, with different thread counts, and compare the state hash per tick (`research/core/loop-and-time.md`).
- **Replay tests**: a recorded input log and expected hash per tick, run in CI.
- **Test runner**: `cargo-nextest` (*memory*) for parallel runs with clear failure output.

### Hardware-dependent tests

GPU tests run on a machine with a GPU; the CI pipeline needs a self-hosted runner for them (*memory*), because hosted runners rarely have one. Software Vulkan (Mesa lavapipe, `README.md`) runs the rendering tests for correctness, not performance.

## Building and releasing

### What we have

A Cargo workspace with a pinned toolchain (`rust-toolchain.toml`, 1.100.0), locked dependencies (`--locked`), and a Linux smoke test script (`scripts/`). CI definitions for Linux and Windows are written but have not run (`docs/checklist.md`).

### What to add

- **A CI matrix**: Linux and Windows on each push; clippy, tests, the determinism and replay tests, the fuzz corpus run; nightly fuzzing and the full image test set.
- **Reproducible builds**: locked dependencies, a pinned toolchain, and a recorded build environment (*memory*; the `cargo --locked` discipline we already follow).
- **Asset cooking in the build** (`assets/gltf-and-import.md`): the cook stage runs before packaging, keyed by content hash, so unchanged assets are skipped.
- **Packaging**: per-platform archives (a Windows folder with an installer, a Linux AppImage or Flatpak, *memory*), with the runtime dependencies bundled or declared.
- **Code signing**: Windows Authenticode with a certificate (*memory*); Apple notarisation on macOS (*memory*); the certificate is a secret, kept out of the repository.
- **Versioning**: semantic versions for the engine, a separate format version for each file type (already in place for the scene format, `D-S19`).
- **Release notes** generated from the decision log and the checklist's completed items.

### Plan

CI on Linux and Windows first, the test set above, asset cooking in the build, then Windows packaging and signing when a Windows build has run. Linux packaging follows.

## What we take

1. Tracy and RenderDoc as the default tools, with the profiling scene and its recorded command.
2. Property tests for the editor's undo and the object model; fuzzing for the file readers.
3. Golden and image tests for every rendering comparison already planned.
4. CI on both platforms with a self-hosted GPU runner for rendering tests.
5. Reproducible, locked builds and a signing process before any public release.
