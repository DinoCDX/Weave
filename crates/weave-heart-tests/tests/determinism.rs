use weave_heart::{Runtime, Transform};
use weave_macros::Component;

#[derive(Debug, Clone, Copy, PartialEq, Component)]
#[component(name = "Health")]
struct Health {
    hp: f32,
}

#[derive(Debug, Clone, PartialEq, Component)]
#[component(name = "Label")]
struct Label {
    text: String,
}

fn hashed_runtime() -> Runtime {
    let mut rt = Runtime::new();
    rt.register_component_hash::<Health>("Health");
    rt.register_component_hash::<Label>("Label");
    let a = rt.spawn(None, "a").expect("spawns");
    rt.insert_component(a, Health { hp: 10.0 });
    rt
}

#[test]
fn a_component_value_change_changes_the_hash() {
    let mut rt = hashed_runtime();
    let a = rt.world().lookup("a").expect("exists");
    let before = rt.state_hash();
    rt.remove_component::<Health>(a);
    rt.insert_component(a, Health { hp: 11.0 });
    assert_ne!(rt.state_hash(), before);
}

#[test]
fn a_component_that_is_added_or_removed_changes_the_hash() {
    let mut rt = hashed_runtime();
    let a = rt.world().lookup("a").expect("exists");
    let with_health = rt.state_hash();
    rt.remove_component::<Health>(a);
    let without = rt.state_hash();
    assert_ne!(with_health, without);
    rt.insert_component(a, Health { hp: 10.0 });
    assert_eq!(
        rt.state_hash(),
        with_health,
        "the same value restores the same hash"
    );
}

#[test]
fn components_that_were_not_registered_are_not_hashed() {
    let mut rt = Runtime::new();
    let a = rt.spawn(None, "a").expect("spawns");
    let before = rt.state_hash();
    rt.insert_component(a, Health { hp: 1.0 });
    assert_eq!(rt.state_hash(), before);
}

#[test]
fn string_values_are_hashed_by_content() {
    let mut rt = Runtime::new();
    rt.register_component_hash::<Label>("Label");
    let a = rt.spawn(None, "a").expect("spawns");
    rt.insert_component(
        a,
        Label {
            text: "one".to_owned(),
        },
    );
    let one = rt.state_hash();
    rt.remove_component::<Label>(a);
    rt.insert_component(
        a,
        Label {
            text: "two".to_owned(),
        },
    );
    assert_ne!(rt.state_hash(), one);
}

#[test]
fn the_seed_is_part_of_the_state() {
    let mut rt = hashed_runtime();
    let default_seed = rt.state_hash();
    rt.reseed(12345);
    assert_ne!(rt.state_hash(), default_seed);
}

#[test]
fn drawing_random_numbers_moves_the_state_and_the_same_seed_repeats_them() {
    let mut a = Runtime::new();
    let mut b = Runtime::new();
    a.reseed(99);
    b.reseed(99);
    let first: Vec<u64> = (0..8).map(|_| a.random_u64()).collect();
    let second: Vec<u64> = (0..8).map(|_| b.random_u64()).collect();
    assert_eq!(first, second);
    assert_eq!(a.state_hash(), b.state_hash());
}

#[test]
fn a_transform_and_a_component_together_agree_between_identical_runs() {
    let run = || {
        let mut rt = hashed_runtime();
        let a = rt.world().lookup("a").expect("exists");
        rt.set_transform(
            a,
            Transform {
                translation: [1.0, 2.0, 3.0],
                rotation: [0.0, 0.0, 0.0, 1.0],
                scale: [1.0; 3],
            },
        );
        for _ in 0..10 {
            rt.update(1.0 / 60.0);
        }
        rt.state_hash()
    };
    assert_eq!(run(), run());
}
