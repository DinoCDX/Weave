use std::time::Instant;

use weave_heart::services::Time;
use weave_heart::{NoListener, Runtime, Script, ScriptContext};

#[derive(Default)]
struct Spinner {
    turns: f32,
}

impl Script<(Time,)> for Spinner {
    fn on_update(&mut self, cx: &mut ScriptContext<'_, (Time,)>) {
        self.turns += cx.time().delta();
    }
}

fn scene(objects: usize, scripted: usize) -> Runtime {
    let mut rt = Runtime::new();
    rt.register_script("Spinner", Spinner::default).unwrap();
    let mut created = Vec::with_capacity(objects);
    for i in 0..objects {
        let object = rt.spawn(None, &format!("object{i}")).unwrap();
        if i < scripted {
            rt.attach_modular(object, "Spinner").unwrap();
        }
        created.push(object);
    }
    for object in created {
        rt.commands().load(object);
    }
    rt.update(0.0);
    rt
}

fn measure(label: &str, objects: usize, scripted: usize, frames: usize) -> String {
    let mut rt = scene(objects, scripted);
    for _ in 0..10 {
        rt.update(0.016);
    }
    let mut best = f64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..frames {
            let _ = rt.tick(0.016, &mut NoListener);
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e6 / frames as f64);
    }
    let per_frame = best;
    let per_object_ns = per_frame * 1000.0 / objects as f64;
    let line = format!(
        "{label:<28} best of 7; objects={objects:<7} scripted={scripted:<7} {per_frame:>10.1} us/frame {per_object_ns:>8.1} ns/object"
    );
    println!("{line}");
    line
}

#[derive(Debug, Clone, Copy, PartialEq, weave_macros::Component)]
#[component(name = "Tag")]
struct Tag(u32);

fn churn(objects: usize, frames: usize) -> String {
    let mut rt = Runtime::new();
    let mut handles = Vec::with_capacity(objects);
    for i in 0..objects {
        handles.push(rt.spawn(None, &format!("churn{i}")).unwrap());
    }
    let mut best = f64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        for frame in 0..frames {
            for &object in &handles {
                let _ = rt.insert_component(object, Tag(frame as u32));
            }
            for &object in &handles {
                let _ = rt.remove_component::<Tag>(object);
            }
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e6 / frames as f64);
    }
    let per_op_ns = best * 1000.0 / (2.0 * objects as f64);
    let line = format!(
        "{:<28} best of 7; objects={objects:<7} insert+remove {best:>10.1} us/frame {per_op_ns:>8.1} ns/op",
        "component churn (unloaded)"
    );
    println!("{line}");
    line
}

fn main() {
    let frames = 200;
    let lines = [
        measure("plain objects", 10_000, 0, frames),
        measure("half scripted", 10_000, 5_000, frames),
        measure("all scripted", 10_000, 10_000, frames),
        measure("plain objects, large", 100_000, 0, 50),
        churn(10_000, 20),
    ];
    if let Ok(log) = std::env::var("WEAVE_BENCH_LOG") {
        let entry = weave_bench::Entry::new(
            &std::env::var("WEAVE_BENCH_ID").unwrap_or_else(|_| "HB-UNNAMED".to_owned()),
            "heart tick, recorded by heart-bench",
            "cargo run --release -p heart-bench",
            &lines.join("; "),
        );
        weave_bench::append_entry(std::path::Path::new(&log), &entry)
            .expect("the benchmark log accepts the entry");
    }
}
