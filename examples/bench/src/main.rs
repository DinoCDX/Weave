use std::path::Path;
use std::time::Instant;

use weave_bench::fixture;
use weave_bench::zones::Zones;
use weave_bench::{Entry, append_entry, host_info, next_run_id};
use weave_heart::{FixedClock, NoListener};

const OBJECTS: usize = 10_000;
const FRAME: f64 = 1.0 / 60.0;
const TICK_WARMUP: usize = 20;
const TICK_RUNS: usize = 200;
const IO_WARMUP: usize = 3;
const IO_RUNS: usize = 15;
const CHURN_FRAMES: usize = 10;

fn main() {
    let log = Path::new("docs/benchmarks.md");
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

    let total = started.elapsed();
    let mut lines = vec![
        format!(
            "fixture {OBJECTS} objects, fingerprint {fingerprint:#018x}, {ticks_run} ticks measured"
        ),
        format!("heart.churn: {per_op_ns:.1} ns per insert or remove (unloaded objects)"),
    ];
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
