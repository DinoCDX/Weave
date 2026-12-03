use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use weave_bench::fixture;
use weave_bench::render_fixture::{
    dense_camera, dense_instances, gpu_lights, showcase_camera, showcase_instances,
};
use weave_bench::zones::Zones;
use weave_bench::{Entry, append_entry, host_info, next_run_id};
use weave_heart::{FixedClock, NoListener};

struct CountingAlloc;

static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);

// SAFETY: every call forwards unchanged to the system allocator; the only addition is a counter increment.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

const OBJECTS: usize = 10_000;
const FRAME: f64 = 1.0 / 60.0;
const TICK_WARMUP: usize = 20;
const TICK_RUNS: usize = 200;
const IO_WARMUP: usize = 3;
const IO_RUNS: usize = 15;
const CHURN_FRAMES: usize = 10;

fn main() {
    let log = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/benchmarks.md"
    ));
    let started = Instant::now();
    let mut zones = Zones::new();
    let registry = fixture::registry().expect("the fixture registers");

    let mut scene = fixture::profiling_scene(OBJECTS).expect("the fixture builds");
    let fingerprint = scene.state_hash();
    let mut clock = FixedClock::new(FRAME, 8).expect("valid clock");
    for _ in 0..TICK_WARMUP {
        scene.advance(&mut clock, FRAME, &mut NoListener);
    }
    let ticks_before = scene.tick_count();
    for _ in 0..TICK_RUNS {
        zones.time("heart.tick", || {
            scene.advance(&mut clock, FRAME, &mut NoListener)
        });
    }
    let ticks_run = scene.tick_count() - ticks_before;
    let allocs_before = ALLOCATIONS.load(Ordering::Relaxed);
    for _ in 0..TICK_RUNS {
        scene.advance(&mut clock, FRAME, &mut NoListener);
    }
    let allocs_per_tick =
        (ALLOCATIONS.load(Ordering::Relaxed) - allocs_before) as f64 / TICK_RUNS as f64;

    for _ in 0..IO_WARMUP {
        let _ = scene.state_hash();
    }
    for _ in 0..IO_RUNS {
        zones.time("heart.state_hash", || scene.state_hash());
    }

    let mut bytes = Vec::new();
    for _ in 0..IO_WARMUP {
        bytes = weave_loom::save_scene(&scene, &registry).expect("saves");
    }
    for _ in 0..IO_RUNS {
        bytes = zones.time("loom.save", || {
            weave_loom::save_scene(&scene, &registry).expect("saves")
        });
    }
    for _ in 0..IO_WARMUP {
        let mut target = fixture::load_runtime().expect("the fixture registers");
        weave_loom::load_scene(&bytes, &registry, &mut target).expect("loads");
    }
    for _ in 0..IO_RUNS {
        let mut target = fixture::load_runtime().expect("the fixture registers");
        zones.time("loom.load", || {
            weave_loom::load_scene(&bytes, &registry, &mut target).expect("loads")
        });
    }

    let mut churn_world = fixture::load_runtime().expect("the fixture registers");
    let mut handles = Vec::with_capacity(OBJECTS);
    for i in 0..OBJECTS {
        handles.push(
            churn_world
                .spawn(None, &format!("c{i}"))
                .expect("names are unique"),
        );
    }
    for _ in 0..IO_WARMUP {
        churn(&mut churn_world, &handles);
    }
    for _ in 0..IO_RUNS {
        zones.time("heart.churn.frame", || churn(&mut churn_world, &handles));
    }
    let churn_stats = zones.stats("heart.churn.frame").expect("churn ran");
    let per_op_ns =
        churn_stats.median.as_secs_f64() * 1e9 / (2.0 * (OBJECTS * CHURN_FRAMES) as f64);

    let gpu_lines = gpu_section(&mut zones);
    let total = started.elapsed();
    let allocation_line = format!(
        "heart.tick allocations: {allocs_per_tick:.2} per tick (scripted scene, {TICK_RUNS} ticks)"
    );
    let mut lines = vec![
        format!(
            "fixture {OBJECTS} objects, fingerprint {fingerprint:#018x}, {ticks_run} ticks measured"
        ),
        format!("heart.churn: {per_op_ns:.1} ns per insert or remove (unloaded objects)"),
    ];
    lines.push(allocation_line);
    lines.extend(
        gpu_lines
            .unwrap_or_else(|| vec!["gpu: no adapter found, GPU scenarios skipped".to_owned()]),
    );
    for name in zones.names() {
        let s = zones.stats(name).expect("zone has samples");
        lines.push(format!(
            "{name}: median {:.1} us (min {:.1}, max {:.1}, {} runs)",
            s.median.as_secs_f64() * 1e6,
            s.min.as_secs_f64() * 1e6,
            s.max.as_secs_f64() * 1e6,
            s.runs
        ));
    }
    lines.push(format!("total wall time {:.2} s", total.as_secs_f64()));
    for line in &lines {
        println!("{line}");
    }

    let existing = std::fs::read_to_string(log).unwrap_or_default();
    let id = next_run_id(&existing, "R-");
    let entry = Entry {
        id: id.clone(),
        title:
            "unified bencher, scripted fixture (supersedes R-001, whose objects were never loaded)"
                .to_owned(),
        command: "cargo run --release -p bench".to_owned(),
        hardware: host_info(),
        date: weave_bench::today(),
        result: lines.join("; "),
    };
    append_entry(log, &entry).expect("the benchmark log accepts the run");
    println!("recorded as {id} in docs/benchmarks.md");
}

fn churn(world: &mut weave_heart::Runtime, handles: &[weave_heart::ObjectHandle]) {
    for frame in 0..CHURN_FRAMES {
        for &object in handles {
            let _ = world.insert_component(object, fixture::Spin { rate: frame as f32 });
        }
        for &object in handles {
            let _ = world.remove_component::<fixture::Spin>(object);
        }
    }
}

const GPU_WARMUP: usize = 5;
const GPU_RUNS: usize = 60;

struct Scenario {
    name: &'static str,
    zone: &'static str,
    instances: usize,
    lights: usize,
    cull: bool,
    occlusion: bool,
    showcase: bool,
}

const SCENARIOS: [Scenario; 5] = [
    Scenario {
        name: "dense-cull-on",
        zone: "gpu.dense-cull-on",
        instances: 10_000,
        lights: 1,
        cull: true,
        occlusion: true,
        showcase: false,
    },
    Scenario {
        name: "dense-cull-off",
        zone: "gpu.dense-cull-off",
        instances: 10_000,
        lights: 1,
        cull: false,
        occlusion: true,
        showcase: false,
    },
    Scenario {
        name: "dense-occlusion-off",
        zone: "gpu.dense-occlusion-off",
        instances: 10_000,
        lights: 1,
        cull: true,
        occlusion: false,
        showcase: false,
    },
    Scenario {
        name: "dense-16-lights",
        zone: "gpu.dense-16-lights",
        instances: 10_000,
        lights: 16,
        cull: true,
        occlusion: true,
        showcase: false,
    },
    Scenario {
        name: "showcase-style",
        zone: "gpu.showcase-style",
        instances: 484,
        lights: 4,
        cull: true,
        occlusion: true,
        showcase: true,
    },
];

fn gpu_section(zones: &mut Zones) -> Option<Vec<String>> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .ok()?;
    let info = adapter.get_info();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
    let mut renderer = weave_eye::Renderer::new_offscreen(
        device,
        queue,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        1280,
        720,
    )
    .ok()?;
    let kind = if info.device_type == wgpu::DeviceType::Cpu {
        "software adapter: CPU emulation, not a GPU result"
    } else {
        "hardware adapter"
    };
    let mut lines = vec![format!(
        "gpu adapter {} ({:?}, {:?}; {kind}); scenarios are offscreen equivalents of render-bench's dense mode and an approximation of showcase",
        info.name, info.backend, info.device_type
    )];
    for scenario in &SCENARIOS {
        lines.push(run_scenario(&mut renderer, scenario, zones));
    }
    Some(lines)
}

fn run_scenario(
    renderer: &mut weave_eye::Renderer,
    scenario: &Scenario,
    zones: &mut Zones,
) -> String {
    renderer.set_culling(scenario.cull);
    renderer.set_occlusion_culling(scenario.occlusion);
    renderer.set_shadows(scenario.showcase);
    renderer.set_ambient_occlusion(scenario.showcase);
    renderer.set_environment_reflections(scenario.showcase);
    let maps = if scenario.showcase {
        let rgba = weave_eye::bumps_normal_rgba(256, 8, 1.0);
        match weave_eye::NormalMap::from_rgba(256, 256, &rgba) {
            Ok(map) => vec![map],
            Err(error) => return format!("gpu {}: normal map failed: {error}", scenario.name),
        }
    } else {
        let flat: Vec<u8> = [128u8, 128, 255, 255].repeat(16);
        match weave_eye::NormalMap::from_rgba(4, 4, &flat) {
            Ok(map) => vec![map],
            Err(error) => return format!("gpu {}: flat normal map failed: {error}", scenario.name),
        }
    };
    if let Err(error) = renderer.set_normal_maps(&maps) {
        return format!("gpu {}: normal maps failed: {error}", scenario.name);
    }

    let (instances, camera) = if scenario.showcase {
        (showcase_instances(scenario.instances), showcase_camera())
    } else {
        (dense_instances(scenario.instances), dense_camera())
    };
    let lights = gpu_lights(scenario.lights, scenario.showcase);
    let params = weave_eye::FrameParams {
        exposure: 1.0,
        ambient: 0.2,
    };
    let batches = [weave_eye::Batch::new(weave_eye::CUBE, &instances)];

    for _ in 0..GPU_WARMUP {
        if renderer.draw(&camera, &lights, &params, &batches).is_err() {
            return format!("gpu {}: the frame could not be drawn", scenario.name);
        }
        renderer.wait_idle();
    }
    for _ in 0..GPU_RUNS {
        zones.time(scenario.zone, || {
            let _ = renderer.draw(&camera, &lights, &params, &batches);
            renderer.wait_idle();
        });
    }
    let Ok(frame) = zones.stats(scenario.zone) else {
        return format!("gpu {}: no frames were timed", scenario.name);
    };
    let mut passes = Vec::new();
    if renderer.gpu_timestamps_supported() {
        for name in renderer.pass_names() {
            if let Some(timing) = renderer.gpu_timing(name) {
                passes.push(format!(
                    "{name} {:.1} us",
                    timing.average().as_secs_f64() * 1e6
                ));
            }
        }
    } else {
        passes.push("per-pass GPU times not measured (timestamp queries unsupported)".to_owned());
    }
    format!(
        "gpu {}: {} instances, {} lights, cull {}, occlusion {}, shadows/AO/normals {}; frame median {:.1} us (min {:.1}, max {:.1}, {} runs); passes: {}",
        scenario.name,
        instances.len(),
        lights.len(),
        if scenario.cull { "on" } else { "off" },
        if scenario.occlusion { "on" } else { "off" },
        if scenario.showcase { "on" } else { "off" },
        frame.median.as_secs_f64() * 1e6,
        frame.min.as_secs_f64() * 1e6,
        frame.max.as_secs_f64() * 1e6,
        frame.runs,
        passes.join(", ")
    )
}
