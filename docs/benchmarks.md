# Benchmarks

Only measurements of the current code, with the hardware they were taken on. Old runs were removed: software-driver (lavapipe) GPU timings measure a CPU emulation, not a GPU, and earlier code versions no longer exist to compare against. A number is a performance claim only if it is listed here with a command that reproduces it.

## Reference scene

`weave_bench::fixture::profiling_scene(objects)` builds the same scene every time: a seeded set of objects in trees of sixteen, transforms drawn from a fixed random sequence, a `Spin` component on every third object, and a persistent group `spinning`. Its fingerprint (`Runtime::state_hash`) for 10,000 objects is `0x0fd9e62c08368db9`, pinned by a test. Any change to the generator or to the heart's hashing changes it, and the test says so. A benchmark that uses the fixture records the fingerprint in its entry, so two entries can be compared only when their fingerprints match.

The fixture is saved and loaded through `weave-loom` in a test, and the loaded world has the same fingerprint.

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

### Variance on the development VM

The same release binary gave different all-scripted heart numbers minutes apart: 334.6 µs per frame in one run and 499.2 µs in the next (C-004 and its preceding run). Quote a range from several runs, with the spread, not a single value. The harness (`crates/weave-bench`) reports min, median and max for each measurement; the heart benchmark keeps its own best-of-seven loop so its numbers stay comparable with C-001.

Recording: run `cargo run --release -p bench`. It times the CPU benchmarks on the reference scene and appends one `R-` entry to this file (D-77). `heart-bench` can still record through `WEAVE_BENCH_LOG` and `WEAVE_BENCH_ID`; it is superseded for CPU results.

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

### C-004: heart tick, recorded by heart-bench

- Recorded: 2026-11-30
- Command: `cargo run --release -p heart-bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: plain objects                best of 7; objects=10000   scripted=0             65.7 us/frame      6.6 ns/object; half scripted                best of 7; objects=10000   scripted=5000         180.4 us/frame     18.0 ns/object; all scripted                 best of 7; objects=10000   scripted=10000        499.2 us/frame     49.9 ns/object; plain objects, large         best of 7; objects=100000  scripted=0           1175.0 us/frame     11.8 ns/object

### C-005: heart tick, recorded by heart-bench

- Recorded: 2026-11-30
- Command: `cargo run --release -p heart-bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: plain objects                best of 7; objects=10000   scripted=0             63.6 us/frame      6.4 ns/object; half scripted                best of 7; objects=10000   scripted=5000         151.8 us/frame     15.2 ns/object; all scripted                 best of 7; objects=10000   scripted=10000        367.4 us/frame     36.7 ns/object; plain objects, large         best of 7; objects=100000  scripted=0            917.1 us/frame      9.2 ns/object; component churn (unloaded)   best of 7; objects=10000   insert+remove     1471.9 us/frame     73.6 ns/op

### R-001: unified bencher (cargo run --release -p bench)

- Recorded: 2026-11-30
- Command: `cargo run --release -p bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: fixture 10000 objects, fingerprint 0x0fd9e62c08368db9; heart.churn.op: median 0.1 us (min 0.1, max 0.1, 1 runs); heart.setup: median 3129.6 us (min 3129.6, max 3129.6, 1 runs); heart.state_hash: median 2991.9 us (min 2991.9, max 2991.9, 1 runs); heart.tick: median 0.1 us (min 0.1, max 0.1, 1 runs); loom.load: median 9421.2 us (min 9421.2, max 9421.2, 1 runs); loom.save: median 4581.5 us (min 4581.5, max 4581.5, 1 runs); total wall time 0.60 s

### R-002: unified bencher, scripted fixture (supersedes R-001, whose objects were never loaded)

- Recorded: 2026-12-01
- Command: `cargo run --release -p bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: fixture 10000 objects, fingerprint 0x64f75e502713ebb1, 200 ticks measured; heart.churn: 70.9 ns per insert or remove (unloaded objects); heart.churn.frame: median 14177.0 us (min 14101.0, max 14350.8, 15 runs); heart.state_hash: median 4177.2 us (min 4156.1, max 4197.5, 15 runs); heart.tick: median 115.5 us (min 113.8, max 144.9, 200 runs); loom.load: median 9298.6 us (min 9217.8, max 9608.0, 15 runs); loom.save: median 4884.7 us (min 4771.7, max 5300.1, 15 runs); total wall time 0.66 s

### R-003: unified bencher, scripted fixture (supersedes R-001, whose objects were never loaded)

- Recorded: 2026-12-01
- Command: `cargo run --release -p bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: fixture 10000 objects, fingerprint 0x64f75e502713ebb1, 200 ticks measured; heart.churn: 74.1 ns per insert or remove (unloaded objects); heart.churn.frame: median 14817.6 us (min 14521.6, max 16760.6, 15 runs); heart.state_hash: median 4569.8 us (min 4533.1, max 6024.1, 15 runs); heart.tick: median 119.5 us (min 115.3, max 248.5, 200 runs); loom.load: median 11634.0 us (min 11416.3, max 15907.0, 15 runs); loom.save: median 6773.9 us (min 6365.8, max 14287.7, 15 runs); total wall time 0.82 s

### R-004: unified bencher, scripted fixture (supersedes R-001, whose objects were never loaded)

- Recorded: 2026-12-01
- Command: `cargo run --release -p bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: fixture 10000 objects, fingerprint 0x64f75e502713ebb1, 200 ticks measured; heart.churn: 76.9 ns per insert or remove (unloaded objects); heart.tick allocations: 0.00 per tick (scripted scene, 200 ticks); heart.churn.frame: median 15378.0 us (min 15047.9, max 18734.1, 15 runs); heart.state_hash: median 4797.3 us (min 4757.4, max 5101.0, 15 runs); heart.tick: median 122.4 us (min 120.0, max 203.9, 200 runs); loom.load: median 11902.2 us (min 11718.3, max 12484.8, 15 runs); loom.save: median 6980.0 us (min 6538.9, max 7590.0, 15 runs); total wall time 0.82 s

### R-005: unified bencher, scripted fixture (supersedes R-001, whose objects were never loaded)

- Recorded: 2026-12-02
- Command: `cargo run --release -p bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: fixture 10000 objects, fingerprint 0x64f75e502713ebb1, 200 ticks measured; heart.churn: 72.0 ns per insert or remove (unloaded objects); heart.tick allocations: 0.00 per tick (scripted scene, 200 ticks); gpu adapter llvmpipe (LLVM 20.1.2, 256 bits) (Vulkan, Cpu; software adapter: CPU emulation, not a GPU result); 10000 cubes; frame median 151231.7 us (min 143851.0, max 167682.9, 60 runs); passes: cull 0.0 us, shadow 0.0 us, clear 0.0 us, depth 0.0 us, hzb 0.0 us, cull2 0.0 us, depth2 0.0 us, ao 0.0 us, ao_blur 0.0 us, opaque 0.0 us, transparent 0.0 us, post 0.0 us; gpu.frame: median 151231.7 us (min 143851.0, max 167682.9, 60 runs); heart.churn.frame: median 14394.2 us (min 14089.9, max 14565.3, 15 runs); heart.state_hash: median 4394.6 us (min 4310.0, max 6315.8, 15 runs); heart.tick: median 119.7 us (min 115.9, max 222.2, 200 runs); loom.load: median 10482.3 us (min 10338.8, max 10958.6, 15 runs); loom.save: median 5921.2 us (min 5502.7, max 6560.9, 15 runs); total wall time 21.37 s

### R-006: unified bencher, scripted fixture (supersedes R-001, whose objects were never loaded)

- Recorded: 2026-12-02
- Command: `cargo run --release -p bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: fixture 10000 objects, fingerprint 0x64f75e502713ebb1, 200 ticks measured; heart.churn: 74.6 ns per insert or remove (unloaded objects); heart.tick allocations: 0.00 per tick (scripted scene, 200 ticks); gpu adapter llvmpipe (LLVM 20.1.2, 256 bits) (Vulkan, Cpu; software adapter: CPU emulation, not a GPU result); 10000 cubes; frame median 151364.7 us (min 145296.7, max 164172.8, 60 runs); passes: cull 0.0 us, shadow 0.0 us, clear 0.0 us, depth 0.0 us, hzb 0.0 us, cull2 0.0 us, depth2 0.0 us, ao 0.0 us, ao_blur 0.0 us, opaque 0.0 us, transparent 0.0 us, post 0.0 us; gpu.frame: median 151364.7 us (min 145296.7, max 164172.8, 60 runs); heart.churn.frame: median 14917.5 us (min 14713.5, max 15824.9, 15 runs); heart.state_hash: median 4345.6 us (min 4157.6, max 4483.3, 15 runs); heart.tick: median 122.2 us (min 120.2, max 196.9, 200 runs); loom.load: median 9859.2 us (min 9466.7, max 11227.6, 15 runs); loom.save: median 5173.9 us (min 4917.8, max 5501.8, 15 runs); total wall time 10.95 s

### R-007: unified bencher, scripted fixture (supersedes R-001, whose objects were never loaded)

- Recorded: 2026-12-02
- Command: `cargo run --release -p bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: fixture 10000 objects, fingerprint 0x64f75e502713ebb1, 200 ticks measured; heart.churn: 72.3 ns per insert or remove (unloaded objects); heart.tick allocations: 0.00 per tick (scripted scene, 200 ticks); gpu adapter llvmpipe (LLVM 20.1.2, 256 bits) (Vulkan, Cpu; software adapter: CPU emulation, not a GPU result); 10000 cubes; frame median 163363.9 us (min 156006.9, max 194503.3, 60 runs); passes: per-pass GPU times not measured (timestamp queries unsupported); gpu.frame: median 163363.9 us (min 156006.9, max 194503.3, 60 runs); heart.churn.frame: median 14451.2 us (min 14217.3, max 14504.8, 15 runs); heart.state_hash: median 4425.6 us (min 4319.9, max 4473.0, 15 runs); heart.tick: median 117.8 us (min 114.0, max 163.5, 200 runs); loom.load: median 10556.7 us (min 10430.6, max 10958.6, 15 runs); loom.save: median 6122.2 us (min 5716.2, max 6330.3, 15 runs); total wall time 11.82 s

### R-008: unified bencher, scripted fixture (supersedes R-001, whose objects were never loaded)

- Recorded: 2026-12-02
- Command: `cargo run --release -p bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: fixture 10000 objects, fingerprint 0x64f75e502713ebb1, 200 ticks measured; heart.churn: 73.2 ns per insert or remove (unloaded objects); heart.tick allocations: 0.00 per tick (scripted scene, 200 ticks); gpu adapter llvmpipe (LLVM 20.1.2, 256 bits) (Vulkan, Cpu; software adapter: CPU emulation, not a GPU result); scenarios are offscreen equivalents of render-bench's dense mode and an approximation of showcase; gpu dense-cull-on: normal maps failed: could not decode the texture: between 1 and 64 normal maps are supported, got 0; gpu dense-cull-off: normal maps failed: could not decode the texture: between 1 and 64 normal maps are supported, got 0; gpu dense-occlusion-off: normal maps failed: could not decode the texture: between 1 and 64 normal maps are supported, got 0; gpu dense-16-lights: normal maps failed: could not decode the texture: between 1 and 64 normal maps are supported, got 0; gpu showcase-style: 485 instances, 4 lights, cull on, occlusion on, shadows/AO/normals on; frame median 128565.6 us (min 124290.7, max 156617.6, 60 runs); passes: per-pass GPU times not measured (timestamp queries unsupported); gpu.showcase-style: median 128565.6 us (min 124290.7, max 156617.6, 60 runs); heart.churn.frame: median 14648.7 us (min 14440.1, max 15108.5, 15 runs); heart.state_hash: median 4297.7 us (min 4285.4, max 4410.5, 15 runs); heart.tick: median 116.5 us (min 114.0, max 157.4, 200 runs); loom.load: median 10341.8 us (min 10179.4, max 11022.8, 15 runs); loom.save: median 5758.3 us (min 5531.4, max 6091.5, 15 runs); total wall time 14.71 s

### R-009: unified bencher, scripted fixture (supersedes R-001, whose objects were never loaded)

- Recorded: 2026-12-02
- Command: `cargo run --release -p bench`
- Hardware: Intel(R) Xeon(R) Processor @ 2.30GHz; 1 logical cores; 3.9 GiB RAM; linux x86_64
- Result: fixture 10000 objects, fingerprint 0x64f75e502713ebb1, 200 ticks measured; heart.churn: 74.7 ns per insert or remove (unloaded objects); heart.tick allocations: 0.00 per tick (scripted scene, 200 ticks); gpu adapter llvmpipe (LLVM 20.1.2, 256 bits) (Vulkan, Cpu; software adapter: CPU emulation, not a GPU result); scenarios are offscreen equivalents of render-bench's dense mode and an approximation of showcase; gpu dense-cull-on: 10000 instances, 1 lights, cull on, occlusion on, shadows/AO/normals off; frame median 88069.4 us (min 81251.2, max 126189.7, 60 runs); passes: per-pass GPU times not measured (timestamp queries unsupported); gpu dense-cull-off: 10000 instances, 1 lights, cull off, occlusion on, shadows/AO/normals off; frame median 73816.6 us (min 70958.3, max 99665.4, 60 runs); passes: per-pass GPU times not measured (timestamp queries unsupported); gpu dense-occlusion-off: 10000 instances, 1 lights, cull on, occlusion off, shadows/AO/normals off; frame median 79346.3 us (min 77013.3, max 96780.5, 60 runs); passes: per-pass GPU times not measured (timestamp queries unsupported); gpu dense-16-lights: 10000 instances, 16 lights, cull on, occlusion on, shadows/AO/normals off; frame median 109410.4 us (min 106745.0, max 144955.8, 60 runs); passes: per-pass GPU times not measured (timestamp queries unsupported); gpu showcase-style: 485 instances, 4 lights, cull on, occlusion on, shadows/AO/normals on; frame median 122014.8 us (min 116828.5, max 149915.0, 60 runs); passes: per-pass GPU times not measured (timestamp queries unsupported); gpu.dense-16-lights: median 109410.4 us (min 106745.0, max 144955.8, 60 runs); gpu.dense-cull-off: median 73816.6 us (min 70958.3, max 99665.4, 60 runs); gpu.dense-cull-on: median 88069.4 us (min 81251.2, max 126189.7, 60 runs); gpu.dense-occlusion-off: median 79346.3 us (min 77013.3, max 96780.5, 60 runs); gpu.showcase-style: median 122014.8 us (min 116828.5, max 149915.0, 60 runs); heart.churn.frame: median 14948.1 us (min 14620.6, max 15206.5, 15 runs); heart.state_hash: median 4596.0 us (min 4489.7, max 4745.0, 15 runs); heart.tick: median 118.9 us (min 114.3, max 226.5, 200 runs); loom.load: median 11888.4 us (min 11557.8, max 13245.0, 15 runs); loom.save: median 6728.3 us (min 6248.7, max 7807.9, 15 runs); total wall time 32.33 s
