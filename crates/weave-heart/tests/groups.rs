use weave_heart::{GroupError, MAX_GROUP_NAME, Runtime};

fn three() -> (
    Runtime,
    weave_heart::ObjectHandle,
    weave_heart::ObjectHandle,
    weave_heart::ObjectHandle,
) {
    let mut rt = Runtime::new();
    let a = rt.spawn(None, "a").expect("spawns");
    let b = rt.spawn(None, "b").expect("spawns");
    let c = rt.spawn(None, "c").expect("spawns");
    (rt, a, b, c)
}

#[test]
fn an_object_joins_and_leaves_a_group_and_each_change_reports_whether_it_happened() {
    let (mut rt, a, _, _) = three();
    assert_eq!(rt.join_group(a, "doors"), Ok(true));
    assert_eq!(
        rt.join_group(a, "doors"),
        Ok(false),
        "joining twice changes nothing"
    );
    assert!(rt.world().is_in_group(a, "doors"));
    assert!(rt.leave_group(a, "doors"));
    assert!(!rt.leave_group(a, "doors"), "leaving twice changes nothing");
    assert!(!rt.world().is_in_group(a, "doors"));
}

#[test]
fn members_come_back_in_stable_id_order_not_insertion_order() {
    let (mut rt, a, b, c) = three();
    rt.join_group(c, "enemies").expect("joins");
    rt.join_group(a, "enemies").expect("joins");
    rt.join_group(b, "enemies").expect("joins");
    let names: Vec<String> = rt
        .world()
        .group_members("enemies")
        .into_iter()
        .map(|h| rt.world().name(h).expect("named").to_string())
        .collect();
    assert_eq!(names, vec!["a", "b", "c"]);
}

#[test]
fn groups_of_an_object_are_sorted_and_complete() {
    let (mut rt, a, _, _) = three();
    rt.join_group(a, "zeta").expect("joins");
    rt.join_group(a, "alpha").expect("joins");
    let groups: Vec<String> = rt
        .world()
        .groups_of(a)
        .iter()
        .map(|g| g.to_string())
        .collect();
    assert_eq!(groups, vec!["alpha", "zeta"]);
}

#[test]
fn despawning_an_object_removes_it_from_every_group() {
    let (mut rt, a, b, _) = three();
    rt.join_group(a, "shared").expect("joins");
    rt.join_group(b, "shared").expect("joins");
    rt.join_group(a, "other").expect("joins");
    assert!(rt.despawn(a));
    let members: Vec<String> = rt
        .world()
        .group_members("shared")
        .into_iter()
        .map(|h| rt.world().name(h).expect("named").to_string())
        .collect();
    assert_eq!(members, vec!["b"]);
    assert!(rt.world().group_members("other").is_empty());
}

#[test]
fn a_group_keeps_its_name_after_its_last_member_leaves() {
    let (mut rt, a, _, _) = three();
    rt.join_group(a, "kept").expect("joins");
    rt.leave_group(a, "kept");
    assert!(
        rt.world()
            .group_names()
            .iter()
            .any(|g| g.as_ref() == "kept")
    );
}

#[test]
fn invalid_names_are_refused_with_the_reason() {
    let (mut rt, a, _, _) = three();
    assert_eq!(rt.join_group(a, ""), Err(GroupError::EmptyName));
    assert_eq!(rt.join_group(a, " padded"), Err(GroupError::PaddedName));
    let long = "x".repeat(MAX_GROUP_NAME + 1);
    assert_eq!(
        rt.join_group(a, &long),
        Err(GroupError::NameTooLong(MAX_GROUP_NAME + 1))
    );
    assert!(
        rt.world().group_names().is_empty(),
        "a refused name creates no group"
    );
}

#[test]
fn persistence_is_a_flag_on_the_group_and_changing_it_is_reported() {
    let (mut rt, a, _, _) = three();
    rt.join_group(a, "saved").expect("joins");
    assert!(!rt.world().group_is_persistent("saved"));
    assert_eq!(rt.set_group_persistent("saved", true), Ok(true));
    assert_eq!(rt.set_group_persistent("saved", true), Ok(false));
    assert!(rt.world().group_is_persistent("saved"));
    assert_eq!(
        rt.set_group_persistent("missing", true),
        Err(GroupError::Unknown("missing".to_owned()))
    );
}

#[test]
fn group_changes_move_the_revision_and_refused_changes_do_not() {
    let (mut rt, a, _, _) = three();
    let start = rt.revision();
    rt.join_group(a, "g").expect("joins");
    let joined = rt.revision();
    assert!(joined > start);
    let _ = rt.join_group(a, "g");
    assert_eq!(rt.revision(), joined, "a no-op join changes nothing");
    let _ = rt.join_group(a, "");
    assert_eq!(rt.revision(), joined, "a refused join changes nothing");
}

#[test]
fn a_stale_handle_cannot_join_a_group() {
    let (mut rt, a, _, _) = three();
    rt.despawn(a);
    assert_eq!(rt.join_group(a, "g"), Err(GroupError::StaleObject));
    assert!(!rt.leave_group(a, "g"));
    assert!(rt.world().groups_of(a).is_empty());
}
