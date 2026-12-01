use weave_heart::{Runtime, Transform};

#[test]
fn a_despawned_handle_is_refused_even_after_its_slot_is_reused() {
    let mut rt = Runtime::new();
    let old = rt.spawn(None, "first").expect("spawns");
    assert!(rt.despawn(old));
    let new = rt.spawn(None, "second").expect("spawns");
    assert_ne!(old, new, "a reused slot is a different handle");
    assert!(!rt.world().contains(old));
    assert!(rt.world().name(old).is_none());
    assert!(!rt.set_transform(old, Transform::default()));
    assert!(rt.world().lookup("first").is_none());
    assert_eq!(
        rt.world().name(new).map(|n| n.to_string()),
        Some("second".to_owned())
    );
}

#[test]
fn a_stale_handle_cannot_be_renamed_or_reparented() {
    let mut rt = Runtime::new();
    let gone = rt.spawn(None, "gone").expect("spawns");
    rt.despawn(gone);
    assert!(rt.rename(gone, "renamed").is_err());
    let other = rt.spawn(None, "other").expect("spawns");
    assert!(rt.reparent(gone, Some(other)).is_err());
}

#[test]
fn handles_compare_by_identity_not_by_name() {
    let mut rt = Runtime::new();
    let a = rt.spawn(None, "same").expect("spawns");
    rt.despawn(a);
    let b = rt.spawn(None, "same").expect("spawns");
    assert_ne!(a, b);
    assert!(rt.world().contains(b));
}
