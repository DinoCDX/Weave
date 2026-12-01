# WeaveEngineX

A 3D game engine in Rust, built for control and efficiency. Pre-alpha; nothing has been released.

- **Engine core** (`weave-heart`): objects with stable IDs, components, scripts, a fixed-timestep clock, object groups, a state hash, and a seeded random source. It depends on no other project crate.
- **Derive macro** (`weave-macros`): the `Component` derive used by the crates that define components.
- **Renderer** (`weave-eye`): wgpu, with clustered lighting, shadows, ambient occlusion, GPU culling, normal maps, and an offscreen mode for the editor.
- **Files** (`weave-loom`): the binary scene (`.wsc`) and object (`.wobj`) formats, version 1, with checksums and validated loading. The layout is in `docs/scene-format.md`.
- **Benchmarks** (`weave-bench`): repeated timing with statistics, a seeded reference scene with a pinned fingerprint, and an append-only log.
- **Editor** (`weaver-editor`): the document model, with undoable edits, fuzzy search, and autocomplete logic. The editor UI is being built from Godot Engine's editor (MIT); see `docs/editor.md`.

Start with [docs/plan.md](docs/plan.md) for direction, and [docs/checklist.md](docs/checklist.md) for what is finished and what remains.

## Build and test

Requirements: Rust 1.100.0 (pinned in `rust-toolchain.toml`; rustup installs it). Vulkan on Linux or DirectX 12 on Windows for the window examples. Windows has not been run yet.

```
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

## Benchmarks

One command runs the benchmarks and records the run:

```
cargo run --release -p bench
```

It times the heart tick, the state hash, saving and loading, and component churn on the pinned reference scene, prints the statistics, and appends one entry to `docs/benchmarks.md` under the next free `R-` ID. The GPU benchmarks (`render-bench`, `showcase`) still run separately, because they need a GPU; they fold into the one command when the reference GPU can run them.

## Examples

```
cargo run --release -p showcase          # lit demo scene
cargo run --release -p triangle          # minimal wgpu window
```

Without a display, the window examples cannot open. Software Vulkan (Mesa `lavapipe`) can run them under Xvfb, but its timings are not performance results.

## Layout

```
crates/weave-heart        object world, components, scripts, lifecycle, clock, groups, state hash
crates/weave-heart-tests  integration tests that use the derive macro (kept out of the heart)
crates/weave-macros       the Component derive
crates/weave-eye          renderer
crates/weave-loom         scene and object files
crates/weave-bench        benchmark harness, reference scene, benchmark log
crates/weaver-editor      editor document model, undo, fuzzy search, autocomplete logic
examples/                 triangle, cube, showcase, render-bench, heart-bench, bench
docs/                     plan, checklist, research, decisions, benchmarks, formats
research/                 the research behind the plan (start at docs/research/README.md)
scripts/                  check scripts per platform, the Linux smoke test, the test-model download
assets/                   Godot icons and font for the editor, test-model notes
```

Test models are downloaded, not committed: `scripts/fetch-test-models.sh` (see `docs/models.md`).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the rules, including the crate dependency rules and the review checklist. Decisions that change a recorded choice go in [docs/decisions.md](docs/decisions.md).

## Licence

MIT or Apache-2.0, at your option. Godot Engine (MIT) is the base of the editor; its licence notice is kept with the copied files.
