use weave_heart::{Runtime, Transform};

fn build(order: &[&str]) -> Runtime {
    let mut rt = Runtime::new();
    for name in order {
        rt.spawn(None, name).expect("spawns");
    }
    rt
}

#[test]
fn the_same_construction_gives_the_same_hash() {
    let a = build(&["one", "two", "three"]);
    let b = build(&["one", "two", "three"]);
    assert_eq!(a.state_hash(), b.state_hash());
}

#[test]
fn a_transform_change_changes_the_hash() {
    let mut rt = build(&["one"]);
    let before = rt.state_hash();
    let handle = rt.world().lookup("one").expect("exists");
    rt.set_transform(
        handle,
        Transform {
            translation: [1.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        },
    );
    assert_ne!(rt.state_hash(), before);
}

#[test]
fn a_negative_zero_translation_hashes_differently_from_positive_zero() {
    let mut rt = build(&["one"]);
    let handle = rt.world().lookup("one").expect("exists");
    rt.set_transform(
        handle,
        Transform {
            translation: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        },
    );
    let positive = rt.state_hash();
    rt.set_transform(
        handle,
        Transform {
            translation: [-0.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        },
    );
    assert_ne!(rt.state_hash(), positive);
}

#[test]
fn a_group_membership_changes_the_hash_and_leaving_restores_it() {
    let mut rt = build(&["one"]);
    let handle = rt.world().lookup("one").expect("exists");
    let before = rt.state_hash();
    rt.join_group(handle, "doors").expect("joins");
    assert_ne!(rt.state_hash(), before);
    rt.leave_group(handle, "doors");
    assert!(!rt.world().is_in_group(handle, "doors"));
    let mut replay = build(&["one"]);
    let replay_handle = replay.world().lookup("one").expect("exists");
    replay.join_group(replay_handle, "doors").expect("joins");
    replay.leave_group(replay_handle, "doors");
    assert_eq!(
        rt.state_hash(),
        replay.state_hash(),
        "a group keeps its name after its last member leaves, and that is part of the state"
    );
}

#[test]
fn a_persistence_flag_changes_the_hash() {
    let mut rt = build(&["one"]);
    let handle = rt.world().lookup("one").expect("exists");
    rt.join_group(handle, "doors").expect("joins");
    let runtime_only = rt.state_hash();
    rt.set_group_persistent("doors", true).expect("exists");
    assert_ne!(rt.state_hash(), runtime_only);
}

#[test]
fn ticks_change_the_hash() {
    let mut rt = build(&["one"]);
    let before = rt.state_hash();
    rt.update(1.0 / 60.0);
    assert_ne!(rt.state_hash(), before);
    assert_eq!(rt.tick_count(), 1);
}

#[test]
fn two_runs_with_the_same_inputs_agree_tick_by_tick() {
    let run = || {
        let mut rt = build(&["a", "b", "c"]);
        let mut hashes = Vec::new();
        for step in 0..30u32 {
            let dt = 1.0 / 60.0 + f32::from(step as u16 % 3) * 0.001;
            rt.update(dt);
            hashes.push(rt.state_hash());
        }
        hashes
    };
    assert_eq!(run(), run());
}
