use weave_heart::services::Time;
use weave_heart::{Runtime, Script, ScriptContext, Transform, WorldRandom};
use weave_loom::SceneRegistry;
use weave_macros::Component;

pub const FIXTURE_SEED: u64 = 0x000B_E7C4_2026_0001;
pub const GROUP_SIZE: usize = 16;
pub const SPINNER: &str = "Spinner";

#[derive(Debug, Clone, Copy, PartialEq, Component)]
#[component(name = "Spin")]
pub struct Spin {
    pub rate: f32,
}

#[derive(Default)]
pub struct Spinner {
    turns: f32,
}

impl Script<(Time,)> for Spinner {
    fn on_update(&mut self, cx: &mut ScriptContext<'_, (Time,)>) {
        self.turns += cx.time().delta();
    }
}

pub type FixtureResult<T> = Result<T, Box<dyn std::error::Error>>;

pub fn registry() -> FixtureResult<SceneRegistry> {
    let mut registry = SceneRegistry::new();
    registry.register::<Spin>()?;
    Ok(registry)
}

pub fn load_runtime() -> FixtureResult<Runtime> {
    let mut rt = Runtime::new();
    rt.reseed(FIXTURE_SEED);
    rt.register_component_hash::<Spin>("Spin");
    rt.register_script(SPINNER, Spinner::default)?;
    Ok(rt)
}

pub fn profiling_scene(objects: usize) -> FixtureResult<Runtime> {
    let mut rt = load_runtime()?;
    let mut random = WorldRandom::new(FIXTURE_SEED ^ objects as u64);
    let mut handles = Vec::with_capacity(objects);
    for i in 0..objects {
        let parent = if i % GROUP_SIZE == 0 {
            None
        } else {
            Some(handles[i - i % GROUP_SIZE])
        };
        let object = rt.spawn(parent, &format!("p{i}"))?;
        rt.set_transform(
            object,
            Transform {
                translation: [
                    random.unit() * 100.0,
                    random.unit() * 10.0,
                    random.unit() * 100.0,
                ],
                rotation: [0.0, 0.0, 0.0, 1.0],
                scale: [1.0; 3],
            },
        );
        if i % 3 == 0 {
            rt.insert_component(
                object,
                Spin {
                    rate: random.unit(),
                },
            );
            rt.attach_modular(object, SPINNER)?;
            rt.join_group(object, "spinning")?;
        }
        handles.push(object);
    }
    for &object in &handles {
        rt.commands().load(object);
    }
    rt.set_group_persistent("spinning", true)?;
    Ok(rt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_size_always_gives_the_same_scene_fingerprint() {
        assert_eq!(
            profiling_scene(500).expect("builds").state_hash(),
            profiling_scene(500).expect("builds").state_hash()
        );
    }

    #[test]
    fn a_different_size_gives_a_different_fingerprint() {
        assert_ne!(
            profiling_scene(500).expect("builds").state_hash(),
            profiling_scene(501).expect("builds").state_hash()
        );
    }

    #[test]
    fn the_scene_has_the_requested_objects_roots_and_components() {
        let mut rt = profiling_scene(100).expect("builds");
        rt.tick(1.0 / 60.0, &mut weave_heart::NoListener);
        assert_eq!(rt.world().len(), 100);
        assert_eq!(
            rt.world().roots().count(),
            100 / GROUP_SIZE + usize::from(100 % GROUP_SIZE != 0)
        );
        assert_eq!(rt.world().group_members("spinning").len(), 34);
    }

    #[test]
    fn the_scripts_run_every_tick() {
        let mut rt = profiling_scene(60).expect("builds");
        rt.tick(1.0 / 60.0, &mut weave_heart::NoListener);
        let before = rt.state_hash();
        rt.tick(1.0 / 60.0, &mut weave_heart::NoListener);
        assert_ne!(
            rt.state_hash(),
            before,
            "a scripted object changes state each tick"
        );
    }

    #[test]
    fn saving_and_loading_the_fixture_reproduces_its_fingerprint() {
        let original = profiling_scene(300).expect("builds");
        let registry = registry().expect("registers");
        let bytes = weave_loom::save_scene(&original, &registry).expect("saves");
        let mut loaded = load_runtime().expect("registers");
        weave_loom::load_scene(&bytes, &registry, &mut loaded).expect("loads");
        assert_eq!(loaded.state_hash(), original.state_hash());
    }
}

#[cfg(test)]
mod pinned {
    use super::*;

    pub const FINGERPRINT_10K: u64 = 0x64f7_5e50_2713_ebb1;

    #[test]
    fn the_ten_thousand_object_fixture_matches_its_pinned_fingerprint() {
        assert_eq!(
            profiling_scene(10_000).expect("builds").state_hash(),
            FINGERPRINT_10K,
            "the fixture changed; the benchmarks recorded against the old one no longer compare"
        );
    }
}
