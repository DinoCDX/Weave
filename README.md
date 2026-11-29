# WeaveEngineX

A 3D game engine in Rust, built for control and efficiency. Pre-alpha.

- **Engine core** (`weave-heart`): objects with stable IDs, components, scripts, a lifecycle, services, and platform overrides.
- **Renderer** (`weave-eye`): wgpu, with clustered lighting, shadows, ambient occlusion, GPU culling, normal maps, and an offscreen mode for the editor.
- **Files** (`weave-loom`): binary scene (`.wsc`) and object (`.wobj`) formats with checksums and validated loading.
- **Editor** (`weaver-editor`): the document model, with undoable edits. The UI is being built from Godot Engine's editor (see `docs/editor.md`).

Start with [docs/plan.md](docs/plan.md) for direction, and [docs/checklist.md](docs/checklist.md) for what is finished and what remains.

## Build and run

Requirements: Rust 1.100.0 (pinned in `rust-toolchain.toml`, installed automatically by rustup), and a GPU with Vulkan (Linux) or DirectX 12 (Windows). Windows is not yet run.

```
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run --release -p showcase          # lit demo scene
cargo run --release -p triangle          # minimal wgpu window
```

Without a display, the window examples cannot open. Software Vulkan (Mesa `lavapipe`) can run them under Xvfb, but its timings are not performance results.

## Layout

```
crates/weave-heart    object world, components, scripts, lifecycle, services
crates/weave-macros   derive macro for components
crates/weave-eye      renderer
crates/weave-loom     binary scene and object files
crates/weaver-editor  editor document model, undo, fuzzy search, autocomplete logic
examples/             triangle, cube, showcase, render-bench, heart-bench
docs/                 plan, checklist, research, decisions, benchmarks, formats
scripts/              check scripts per platform, Linux smoke test, test model download
assets/               Godot icons and font (for the editor), test-model notes
```

Test models are downloaded, not committed: `scripts/fetch-test-models.sh` (see `docs/models.md` for sources and licences).

## Benchmarks

Only current measurements are kept, each with its command and hardware: [docs/benchmarks.md](docs/benchmarks.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for style rules and the review checklist. Decisions that change a recorded choice go in [docs/decisions.md](docs/decisions.md).

## Licence

MIT or Apache-2.0, at your option. Godot Engine (MIT) is the base of the editor; its licence notice is kept with the copied files.
