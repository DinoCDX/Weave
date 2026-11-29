# Benchmarks

Only measurements of the current code, with the hardware they were taken on. Old runs were removed: software-driver (lavapipe) GPU timings measure a CPU emulation, not a GPU, and earlier code versions no longer exist to compare against. A number is a performance claim only if it is listed here with a command that reproduces it.

## Reference hardware

- **GPU target:** NVIDIA GeForce GTX 1050 (laptop, driver not recorded yet), 60 Hz display.
- **CPU:** Intel Xeon 2.30 GHz, one vCPU, about 4 GB RAM (the development VM). CPU timings below were taken here.

## GPU

### G-001: showcase on the GTX 1050

- **Result:** the showcase scene runs at 60 frames per second (display-limited).
- **Recorded by:** the project owner, on their laptop.
- **Limit:** a 60 Hz display caps the rate, so this shows the frame fits in 16.7 ms but not how much headroom there is.
- **To measure headroom (not yet recorded):** run with the display cap removed and report the frame time and the per-pass breakdown:

```
target\release\showcase --size 1920x1080 --frames 300
target\release\render-bench --scenario dense --count 10000 --cull on --sync on --frames 300
```

Record the GPU name, driver version, and the refresh rate with the result.

## CPU

### C-001: heart tick (weave-heart)

- **Command:** `cargo run --release -p heart-bench`
- **Setup:** 10,000 objects, best of seven runs.
- **Result (last recorded):** 89.6 µs per frame with no scripts (9.0 ns per object); 187.8 µs with half the objects scripted (18.8 ns); 499.8 µs with all scripted (50.0 ns). Run-to-run spread on this VM was large for the scripted cases (36 to 64 ns per object), so only the plain figure should be quoted without a repeat.
- **Status:** re-run before quoting. The heart has changed since this run.

### C-002: scene format (weave-loom, format v2)

- **Result:** a 2,000-object scene (100 roots, 19 children each, transforms and one component per object) is 101,146 bytes. Save takes 0.73 ms, load 2.39 ms.
- **Measured with:** a temporary timing test, release build, 50 repetitions averaged. The test was removed; add a `benches/` or example before quoting again.
- **Note:** load time is dominated by creating objects and components, not by reading the file.

### C-003: ambient-occlusion bake (weave-eye, per-vertex)

- **Result:** the armadillo (50,000 vertices, 100,000 triangles) takes 2.57 s to bake (64 closest-hit rays per vertex); 1.52 s with the earlier 32-ray any-hit bake. The default scene (four sphere LODs, cubes, ground) takes 2.13 s.
- **Measured with:** shell timing of the showcase's startup to first frame, release build, `--frames 1`.
- **Note:** a one-off cost per static mesh. Not per frame.

## Removed

- All lavapipe GPU timings (B-004 to B-016, B-017 to B-022, B-024 to B-026). They measure the CPU driver and were used to find bugs, not to make claims. The bugs they found are recorded in `decisions.md`.
- Format v1 text-format sizes (B-028, B-030). The text format no longer exists.
- Instancing with an override (B-029). It was measured on the text format; re-measure on the binary format before quoting.
