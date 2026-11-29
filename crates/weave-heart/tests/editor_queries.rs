use weave_heart::{ObjectWorld, Transform};

#[derive(Debug, Clone, Copy, PartialEq, weave_macros::Component)]
#[component(name = "Tag")]
struct Tag(u32);

#[test]
fn every_successful_mutation_moves_the_revision_and_failed_ones_do_not() {
    let mut world = ObjectWorld::new();
    let start = world.revision();
    let root = world.spawn(None, "root").expect("spawns");
    let after_spawn = world.revision();
    assert!(after_spawn > start);
    assert!(world.spawn(None, "root").is_err());
    assert_eq!(
        world.revision(),
        after_spawn,
        "a refused spawn changes nothing"
    );
    let child = world.spawn(Some(root), "child").expect("spawns");
    world.rename(child, "renamed").expect("renames");
    let after_rename = world.revision();
    world.set_transform(child, Transform::default());
    let after_transform = world.revision();
    assert!(after_transform > after_rename);
    assert!(world.insert_component(child, Tag(1)));
    let after_insert = world.revision();
    assert!(after_insert > after_transform);
    assert!(world.remove_component::<Tag>(child).is_some());
    assert!(world.revision() > after_insert);
    let before_missing = world.revision();
    assert!(world.remove_component::<Tag>(child).is_none());
    assert_eq!(
        world.revision(),
        before_missing,
        "removing a missing component changes nothing"
    );
    world.reparent(child, None).expect("reparents");
    let after_reparent = world.revision();
    assert!(after_reparent > before_missing);
    let before_noop = world.revision();
    world
        .reparent(child, None)
        .expect("a no-op reparent succeeds");
    assert_eq!(
        world.revision(),
        before_noop,
        "a reparent to the same place changes nothing"
    );
    world.despawn(child);
    assert!(world.revision() > after_reparent);
}

#[test]
fn a_subtree_lists_the_object_then_its_descendants_in_id_order() {
    let mut world = ObjectWorld::new();
    let a = world.spawn(None, "a").expect("spawns");
    let b = world.spawn(Some(a), "b").expect("spawns");
    let c = world.spawn(Some(a), "c").expect("spawns");
    let d = world.spawn(Some(b), "d").expect("spawns");
    assert_eq!(world.subtree(a), vec![a, b, d, c]);
    assert_eq!(world.subtree(b), vec![b, d]);
    world.despawn(b);
    assert!(
        world.subtree(b).is_empty(),
        "a despawned object has an empty subtree"
    );
}

#[test]
fn depth_counts_the_ancestors_of_an_object() {
    let mut world = ObjectWorld::new();
    let a = world.spawn(None, "a").expect("spawns");
    let b = world.spawn(Some(a), "b").expect("spawns");
    let c = world.spawn(Some(b), "c").expect("spawns");
    assert_eq!(world.depth(a), Some(0));
    assert_eq!(world.depth(b), Some(1));
    assert_eq!(world.depth(c), Some(2));
    world.despawn(a);
    assert_eq!(world.depth(c), None, "a despawned object has no depth");
}
