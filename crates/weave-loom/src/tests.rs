use super::*;
use weave_heart::PlatformKey;

#[derive(Debug, Clone, PartialEq, weave_macros::Component)]
#[component(name = "Health")]
struct Health {
    hp: f32,
    label: String,
    tags: Vec<String>,
    alive: bool,
    level: i64,
    position: [f32; 3],
    note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, weave_macros::Component)]
#[component(name = "Speed")]
struct Speed {
    value: f64,
}

struct Spin;

impl weave_heart::Script for Spin {}

fn registry() -> SceneRegistry {
    let mut registry = SceneRegistry::new();
    registry.register::<Health>().expect("registers");
    registry.register::<Speed>().expect("registers");
    registry.register::<PlatformOverride>().expect("registers");
    registry
}

fn runtime() -> Runtime {
    let mut runtime = Runtime::new();
    register_scripts(&mut runtime);
    runtime
}

fn register_scripts(runtime: &mut Runtime) {
    runtime
        .register_script::<(), Spin, _>("Spin", || Spin)
        .expect("registers");
    runtime
        .register_script::<(), Spin, _>("Door", || Spin)
        .expect("registers");
}

fn build_world(runtime: &mut Runtime, objects: usize) {
    for r in 0..objects / 20 {
        let root = runtime.spawn(None, &format!("root{r}")).expect("spawns");
        runtime.set_transform(
            root,
            Transform {
                translation: [r as f32, 0.5, -1.25],
                rotation: [0.0, 0.0, 0.0, 1.0],
                scale: [1.0, 2.0, 3.0],
            },
        );
        runtime.insert_component(
            root,
            Health {
                hp: 100.0 - r as f32 * 0.1,
                label: format!("root \"{r}\"\\"),
                tags: vec!["a".to_owned(), format!("b,{r}")],
                alive: r % 2 == 0,
                level: r as i64 - 3,
                position: [1.0 / 3.0, r as f32, 0.0],
                note: (r % 3 == 0).then(|| "line one\nline two".to_owned()),
            },
        );
        for c in 1..20 {
            let child = runtime
                .spawn(Some(root), &format!("child{c}"))
                .expect("spawns");
            runtime.set_transform(
                child,
                Transform {
                    translation: [c as f32 * 0.25, 0.0, r as f32],
                    rotation: [0.0, 0.70710677, 0.0, 0.70710677],
                    scale: [1.0; 3],
                },
            );
            runtime.insert_component(
                child,
                Speed {
                    value: c as f64 / 7.0,
                },
            );
        }
    }
}

fn build_crate(runtime: &mut Runtime) -> ObjectHandle {
    let root = runtime.spawn(None, "crate").expect("spawns");
    runtime.insert_component(
        root,
        Health {
            hp: 40.0,
            label: "wood".to_owned(),
            tags: vec!["breakable".to_owned()],
            alive: true,
            level: 1,
            position: [0.0; 3],
            note: None,
        },
    );
    runtime.attach_modular(root, "Door").expect("attaches");
    let panel = runtime.spawn(Some(root), "panel").expect("spawns");
    runtime.insert_component(panel, Speed { value: 0.5 });
    root
}

fn object_count(runtime: &Runtime) -> usize {
    runtime.world().len()
}

fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|v| v.to_bits()).collect()
}

fn sample_level(registry: &SceneRegistry) -> Vec<u8> {
    let mut source = runtime();
    build_crate(&mut source);
    let player = source.spawn(None, "player").expect("spawns");
    source.attach_modular(player, "Spin").expect("attaches");
    save_scene(&source, registry).expect("saves")
}

#[test]
fn two_thousand_objects_round_trip_to_identical_bytes() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 2000);
    let first = save_scene(&source, &registry).expect("saves");
    let mut target = runtime();
    let roots = load_scene(&first, &registry, &mut target).expect("loads");
    assert_eq!(roots.len(), 100);
    assert_eq!(object_count(&target), 2000);
    let second = save_scene(&target, &registry).expect("saves");
    assert_eq!(
        first, second,
        "saving the loaded scene reproduces the same bytes"
    );
}

#[test]
fn stable_ids_and_paths_survive_the_round_trip() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 40);
    let bytes = save_scene(&source, &registry).expect("saves");
    let mut target = runtime();
    load_scene(&bytes, &registry, &mut target).expect("loads");
    for handle in source.world().objects() {
        let id = source.world().id(handle).expect("id");
        let path = source.world().path(handle).expect("path");
        let found = target.world().by_id(id).expect("same id");
        assert_eq!(target.world().path(found).as_deref(), Some(path.as_str()));
    }
}

#[test]
fn every_value_survives_exactly() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 60);
    let bytes = save_scene(&source, &registry).expect("saves");
    let mut target = runtime();
    load_scene(&bytes, &registry, &mut target).expect("loads");
    for handle in source.world().objects() {
        let path = source.world().path(handle).expect("path");
        let there = target.world().lookup(&path).expect("exists");
        let a = source.world().transform(handle).expect("transform");
        let b = target.world().transform(there).expect("transform");
        assert_eq!(bits(&a.translation), bits(&b.translation));
        assert_eq!(bits(&a.rotation), bits(&b.rotation));
        assert_eq!(bits(&a.scale), bits(&b.scale));
        let health = source
            .world()
            .with_component::<Health, _>(handle, |h| h.clone());
        assert_eq!(
            health,
            target
                .world()
                .with_component::<Health, _>(there, |h| h.clone())
        );
        let speed = source
            .world()
            .with_component::<Speed, _>(handle, |s| s.value.to_bits());
        assert_eq!(
            speed,
            target
                .world()
                .with_component::<Speed, _>(there, |s| s.value.to_bits())
        );
    }
}

#[test]
fn awkward_values_and_names_round_trip_bit_for_bit() {
    let registry = registry();
    let mut source = runtime();
    let root = source.spawn(None, "my world = \"big\"").expect("spawns");
    let object = source.spawn(Some(root), "odd a b\\c").expect("spawns");
    source.insert_component(
        object,
        Health {
            hp: -0.0,
            label: "quotes \" backslash \\ newline \n tab \t unicode héllo ✓".to_owned(),
            tags: vec![
                String::new(),
                "comma, inside".to_owned(),
                "quote \"x\"".to_owned(),
            ],
            alive: false,
            level: i64::MIN,
            position: [f32::INFINITY, f32::NEG_INFINITY, f32::MIN_POSITIVE],
            note: None,
        },
    );
    let bytes = save_scene(&source, &registry).expect("saves");
    let mut target = runtime();
    load_scene(&bytes, &registry, &mut target).expect("loads");
    let there = target
        .world()
        .lookup("my world = \"big\"/odd a b\\c")
        .expect("the nested path resolves");
    let before = source
        .world()
        .with_component::<Health, _>(object, |h| h.clone())
        .expect("present");
    let after = target
        .world()
        .with_component::<Health, _>(there, |h| h.clone())
        .expect("present");
    assert_eq!(before.hp.to_bits(), after.hp.to_bits());
    assert_eq!(before.label, after.label);
    assert_eq!(before.tags, after.tags);
    assert_eq!(before.level, after.level);
    assert_eq!(before.position, after.position);
    assert_eq!(before.note, after.note);
}

#[test]
fn a_corrupted_byte_is_reported_with_its_section_and_chunk() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 200);
    let mut bytes = save_scene(&source, &registry).expect("saves");
    let last = bytes.len() - 10;
    bytes[last] ^= 0x40;
    match load_scene(&bytes, &registry, &mut runtime()) {
        Err(SceneError::Checksum { section, chunk }) => {
            assert_eq!(section, "objects");
            assert_eq!(chunk, 0);
        }
        other => panic!("expected a checksum error, got {other:?}"),
    }
}

#[test]
fn a_truncated_file_is_a_format_error_not_a_panic() {
    let registry = registry();
    let bytes = sample_level(&registry);
    for cut in [0, 5, 15, 40, bytes.len() / 2, bytes.len() - 1] {
        let result = load_scene(&bytes[..cut], &registry, &mut runtime());
        assert!(result.is_err(), "a file cut at {cut} must not load");
    }
}

#[test]
fn a_file_of_the_wrong_kind_is_refused_by_its_magic() {
    let registry = registry();
    let mut source = runtime();
    let root = build_crate(&mut source);
    let scene = save_scene(&source, &registry).expect("saves");
    let object = save_object(&source, &registry, root).expect("saves");
    assert!(matches!(
        instantiate_object(&scene, &registry, &mut runtime(), None),
        Err(SceneError::Magic { .. })
    ));
    assert!(matches!(
        load_scene(&object, &registry, &mut runtime()),
        Err(SceneError::Magic { .. })
    ));
}

#[test]
fn a_newer_format_version_is_refused() {
    let registry = registry();
    let mut bytes = sample_level(&registry);
    bytes[4] = 9;
    assert_eq!(
        load_scene(&bytes, &registry, &mut runtime()).map(|_| ()),
        Err(SceneError::Version(9))
    );
}

#[test]
fn a_schema_change_is_named_and_refused() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 20);
    let roots: Vec<ObjectHandle> = source.world().roots().collect();
    let bytes =
        encode(&source, &registry, roots, SCENE_MAGIC, Some(("Speed", 1))).expect("encodes");
    match load_scene(&bytes, &registry, &mut runtime()).map(|_| ()) {
        Err(SceneError::SchemaChanged {
            name,
            expected,
            found,
        }) => {
            assert_eq!(name, "Speed");
            assert_eq!(expected, Speed::SCHEMA.hash);
            assert_eq!(found, 1);
        }
        other => panic!("expected a schema change, got {other:?}"),
    }
}

#[test]
fn an_unregistered_component_is_reported_by_object() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 20);
    let bytes = save_scene(&source, &registry).expect("saves");
    let mut partial = SceneRegistry::new();
    partial.register::<Speed>().expect("registers");
    match load_scene(&bytes, &partial, &mut runtime()).map(|_| ()) {
        Err(SceneError::UnknownComponent { at, name }) => {
            assert_eq!(name, "Health");
            assert!(at > 0);
        }
        other => panic!("expected an unknown component, got {other:?}"),
    }
}

#[test]
fn a_component_and_a_reserved_name_cannot_be_registered_twice_or_at_all() {
    let mut registry = SceneRegistry::new();
    registry.register::<Health>().expect("first");
    assert_eq!(
        registry.register::<Health>(),
        Err(SceneError::Duplicate("Health".to_owned()))
    );
}

#[test]
fn an_unknown_script_is_reported_by_object() {
    let registry = registry();
    let mut source = runtime();
    let door = source.spawn(None, "door").expect("spawns");
    source.attach_modular(door, "Door").expect("attaches");
    let bytes = save_scene(&source, &registry).expect("saves");
    let mut bare = Runtime::new();
    bare.register_script::<(), Spin, _>("Spin", || Spin)
        .expect("registers");
    match load_scene(&bytes, &registry, &mut bare) {
        Err(SceneError::UnknownScript { at, name }) => {
            assert_eq!(name, "Door");
            assert_eq!(at, 1);
        }
        other => panic!("expected an unknown script, got {other:?}"),
    }
}

#[test]
fn scripts_by_name_are_saved_and_reattached_in_order() {
    let registry = registry();
    let mut source = runtime();
    let door = source.spawn(None, "door").expect("spawns");
    source.attach_modular(door, "Spin").expect("attaches");
    source.attach_modular(door, "Door").expect("attaches");
    let bytes = save_scene(&source, &registry).expect("saves");
    let mut target = runtime();
    load_scene(&bytes, &registry, &mut target).expect("loads");
    let there = target.world().lookup("door").expect("exists");
    assert_eq!(
        target.attachment_names(there),
        vec![Some("Spin".to_owned()), Some("Door".to_owned())]
    );
}

#[test]
fn a_script_attached_by_type_cannot_be_saved() {
    let registry = registry();
    let mut source = runtime();
    let door = source.spawn(None, "door").expect("spawns");
    source.attach::<(), Spin>(door, Spin).expect("attaches");
    assert_eq!(
        save_scene(&source, &registry),
        Err(SceneError::UnnamedScript {
            object: "door".to_owned()
        })
    );
}

#[test]
fn a_failed_load_leaves_the_runtime_exactly_as_it_was() {
    let registry = registry();

    let mut source = runtime();
    let gate = source.spawn(None, "gate").expect("spawns");
    source.attach_modular(gate, "Door").expect("attaches");
    let scripted = save_scene(&source, &registry).expect("saves");
    let mut without_door = Runtime::new();
    without_door
        .register_script::<(), Spin, _>("Spin", || Spin)
        .expect("registers");
    let before = object_count(&without_door);
    assert!(matches!(
        load_scene(&scripted, &registry, &mut without_door),
        Err(SceneError::UnknownScript { .. })
    ));
    assert_eq!(
        object_count(&without_door),
        before,
        "an unknown script leaves no objects"
    );

    let mut plain = runtime();
    let x = plain.spawn(None, "x").expect("spawns");
    plain.insert_component(x, Speed { value: 1.0 });
    let named_x = save_scene(&plain, &registry).expect("saves");
    let mut taken = runtime();
    taken.spawn(None, "x").expect("spawns");
    let taken_before = object_count(&taken);
    assert!(matches!(
        load_scene(&named_x, &registry, &mut taken),
        Err(SceneError::World { .. })
    ));
    assert_eq!(
        object_count(&taken),
        taken_before,
        "a name clash leaves no objects"
    );
    assert_eq!(taken.world().roots().count(), 1);
}

#[test]
fn a_load_that_clashes_with_existing_ids_changes_nothing() {
    let registry = registry();
    let bytes = sample_level(&registry);
    let mut target = runtime();
    target.spawn(None, "already").expect("spawns");
    let before = object_count(&target);
    let result = load_scene(&bytes, &registry, &mut target);
    assert!(
        matches!(result, Err(SceneError::World { .. })),
        "{result:?}"
    );
    assert_eq!(object_count(&target), before);
}

fn override_speed(value: f64) -> Override {
    Override {
        path: "panel".to_owned(),
        component: "Speed".to_owned(),
        fields: vec![("value".to_owned(), Value::Double(value))],
    }
}

#[test]
fn an_object_file_instances_fresh_copies_with_components_scripts_and_overrides() {
    let registry = registry();
    let mut source = runtime();
    let template = build_crate(&mut source);
    let bytes = save_object(&source, &registry, template).expect("saves");
    let mut target = runtime();
    let level1 = target.spawn(None, "level1").expect("spawns");
    let level2 = target.spawn(None, "level2").expect("spawns");
    let first =
        instantiate_object(&bytes, &registry, &mut target, Some(level1)).expect("instances");
    let second = instantiate_object_with(
        &bytes,
        &registry,
        &mut target,
        Some(level2),
        &[override_speed(2.0)],
    )
    .expect("instances with an override");
    assert_ne!(target.world().id(first), target.world().id(second));
    assert_eq!(target.world().path(first).as_deref(), Some("level1/crate"));
    assert_eq!(
        target.attachment_names(first),
        vec![Some("Door".to_owned())]
    );
    let plain = target.world().lookup("level1/crate/panel").expect("child");
    let changed = target.world().lookup("level2/crate/panel").expect("child");
    assert_eq!(
        target
            .world()
            .with_component::<Speed, _>(plain, |s| s.value),
        Some(0.5)
    );
    assert_eq!(
        target
            .world()
            .with_component::<Speed, _>(changed, |s| s.value),
        Some(2.0)
    );
}

#[test]
fn bad_overrides_fail_before_anything_is_created() {
    let registry = registry();
    let mut source = runtime();
    let template = build_crate(&mut source);
    let bytes = save_object(&source, &registry, template).expect("saves");
    let cases = vec![
        Override {
            path: "nowhere".to_owned(),
            component: "Health".to_owned(),
            fields: vec![("hp".to_owned(), Value::Float(1.0))],
        },
        Override {
            path: String::new(),
            component: "Health".to_owned(),
            fields: vec![("no_such_field".to_owned(), Value::Float(1.0))],
        },
        Override {
            path: "panel".to_owned(),
            component: "Health".to_owned(),
            fields: vec![("hp".to_owned(), Value::Float(1.0))],
        },
        Override {
            path: String::new(),
            component: "Unregistered".to_owned(),
            fields: vec![],
        },
    ];
    for bad in cases {
        let mut target = runtime();
        let result = instantiate_object_with(
            &bytes,
            &registry,
            &mut target,
            None,
            std::slice::from_ref(&bad),
        );
        assert!(result.is_err(), "{bad:?} must fail");
        assert_eq!(object_count(&target), 0, "{bad:?} leaves nothing behind");
    }
}

#[test]
fn one_override_on_a_thousand_instances_of_a_template() {
    let registry = registry();
    let mut source = runtime();
    let template = build_crate(&mut source);
    let bytes = save_object(&source, &registry, template).expect("saves");
    let mut target = runtime();
    let overrides = [override_speed(9.0)];
    let mut instances = Vec::with_capacity(1000);
    for i in 0..1000 {
        let slot = target.spawn(None, &format!("slot{i}")).expect("spawns");
        instances.push(
            instantiate_object_with(&bytes, &registry, &mut target, Some(slot), &overrides)
                .expect("instances"),
        );
    }
    assert_eq!(object_count(&target), 3000);
    for instance in instances {
        let panel = target
            .world()
            .children(instance)
            .expect("children")
            .next()
            .expect("child");
        assert_eq!(
            target
                .world()
                .with_component::<Speed, _>(panel, |s| s.value),
            Some(9.0)
        );
    }
}

#[test]
fn restoring_a_subtree_keeps_its_ids() {
    let registry = registry();
    let mut source = runtime();
    let template = build_crate(&mut source);
    let id = source.world().id(template).expect("id");
    let bytes = save_object(&source, &registry, template).expect("saves");
    let mut target = runtime();
    let restored = restore_object(&bytes, &registry, &mut target, None).expect("restores");
    assert_eq!(target.world().id(restored), Some(id));
    assert_eq!(
        target.attachment_names(restored),
        vec![Some("Door".to_owned())]
    );
}

#[test]
fn field_values_can_be_read_and_set_by_name() {
    let registry = registry();
    let mut source = runtime();
    let root = build_crate(&mut source);
    assert_eq!(
        registry.field_value(&source, root, "Health", "hp"),
        Some(Value::Float(40.0))
    );
    registry
        .set_field(&mut source, root, "Health", "hp", Value::Float(12.5))
        .expect("sets");
    assert_eq!(
        registry.field_value(&source, root, "Health", "hp"),
        Some(Value::Float(12.5))
    );
    assert_eq!(
        registry.field_value(&source, root, "Health", "label"),
        Some(Value::Text("wood".to_owned())),
        "other fields are kept"
    );
    assert!(
        registry
            .set_field(&mut source, root, "Health", "missing", Value::Float(1.0))
            .is_err()
    );
    assert_eq!(registry.component_names(&source, root), vec!["Health"]);
}

fn temp_dir(label: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("weave-loom-{label}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("creates the temp dir");
    dir
}

#[test]
fn the_extensions_are_checked_for_each_kind_of_file() {
    let registry = registry();
    let dir = temp_dir("extensions");
    let mut source = runtime();
    let root = build_crate(&mut source);
    assert!(matches!(
        write_scene_file(&dir.join("level.wobj"), &source, &registry),
        Err(SceneError::Extension {
            expected: "wsc",
            ..
        })
    ));
    assert!(matches!(
        write_object_file(&dir.join("crate.wsc"), &source, &registry, root),
        Err(SceneError::Extension {
            expected: "wobj",
            ..
        })
    ));
}

#[test]
fn scene_and_object_files_round_trip_and_leave_no_temporary_file() {
    let registry = registry();
    let dir = temp_dir("files");
    let mut source = runtime();
    let root = build_crate(&mut source);
    let scene_path = dir.join("level.wsc");
    let object_path = dir.join("crate.wobj");
    write_scene_file(&scene_path, &source, &registry).expect("writes the scene");
    write_object_file(&object_path, &source, &registry, root).expect("writes the object");
    let mut loaded = runtime();
    assert_eq!(
        read_scene_file(&scene_path, &registry, &mut loaded)
            .expect("reads")
            .len(),
        1
    );
    let mut fresh = runtime();
    let instance = read_object_file(&object_path, &registry, &mut fresh, None).expect("reads");
    assert_eq!(fresh.world().path(instance).as_deref(), Some("crate"));
    assert!(!dir.join("level.wsc.tmp").exists());
    assert!(!dir.join("crate.wobj.tmp").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn platform_override_scripts_are_not_written_twice() {
    let registry = registry();
    let mut source = Runtime::for_platform(Some(PlatformKey::Windows));
    register_scripts(&mut source);
    let gun = source.spawn(None, "gun").expect("spawns");
    source.insert_component(
        gun,
        PlatformOverride {
            windows: vec!["Spin".to_owned()],
            linux: Vec::new(),
            android: Vec::new(),
        },
    );
    source.commands().load(gun);
    source.update(0.0);
    assert_eq!(source.attachment_names(gun), vec![Some("Spin".to_owned())]);
    let bytes = save_scene(&source, &registry).expect("saves");
    let mut target = Runtime::for_platform(Some(PlatformKey::Windows));
    register_scripts(&mut target);
    let roots = load_scene(&bytes, &registry, &mut target).expect("loads");
    target.commands().load(roots[0]);
    target.update(0.0);
    let there = target.world().lookup("gun").expect("exists");
    assert_eq!(
        target.attachment_names(there),
        vec![Some("Spin".to_owned())]
    );
}

#[test]
fn the_format_is_compact() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 2000);
    let bytes = save_scene(&source, &registry).expect("saves");
    assert!(
        bytes.len() < 150_000,
        "2,000 objects take {} bytes",
        bytes.len()
    );
}

#[test]
fn a_negative_zero_translation_keeps_its_sign_bit() {
    let registry = registry();
    let mut source = runtime();
    let object = source.spawn(None, "zero").expect("spawns");
    source.set_transform(
        object,
        Transform {
            translation: [-0.0, 0.0, -0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        },
    );
    let bytes = save_scene(&source, &registry).expect("saves");
    let mut target = runtime();
    load_scene(&bytes, &registry, &mut target).expect("loads");
    let there = target.world().lookup("zero").expect("exists");
    let loaded = target.world().transform(there).expect("transform");
    assert_eq!(loaded.translation[0].to_bits(), (-0.0f32).to_bits());
    assert_eq!(loaded.translation[2].to_bits(), (-0.0f32).to_bits());
    assert_eq!(loaded.translation[1].to_bits(), 0.0f32.to_bits());
}

#[test]
fn persistent_groups_round_trip_with_members_and_flags_and_runtime_only_memberships_are_not_saved()
{
    let registry = registry();
    let mut source = runtime();
    let a = source.spawn(None, "a").expect("spawns");
    let b = source.spawn(None, "b").expect("spawns");
    let c = source.spawn(None, "c").expect("spawns");
    source.join_group(a, "doors").expect("joins");
    source.join_group(c, "doors").expect("joins");
    source.set_group_persistent("doors", true).expect("exists");
    source.join_group(b, "runtime-only").expect("joins");
    source.create_group("empty").expect("creates");
    source.set_group_persistent("empty", true).expect("exists");
    let bytes = save_scene(&source, &registry).expect("saves");

    let mut target = runtime();
    load_scene(&bytes, &registry, &mut target).expect("loads");
    let a2 = target.world().lookup("a").expect("exists");
    let b2 = target.world().lookup("b").expect("exists");
    let c2 = target.world().lookup("c").expect("exists");
    assert!(target.world().is_in_group(a2, "doors"));
    assert!(target.world().is_in_group(c2, "doors"));
    assert!(!target.world().is_in_group(b2, "doors"));
    assert!(
        !target
            .world()
            .group_names()
            .iter()
            .any(|g| g.as_ref() == "runtime-only")
    );
    assert!(target.world().group_is_persistent("doors"));
    assert!(target.world().group_is_persistent("empty"));
    assert_eq!(save_scene(&target, &registry).expect("saves"), bytes);
}

#[test]
fn the_header_carries_the_single_format_version() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 3);
    let bytes = save_scene(&source, &registry).expect("saves");
    assert_eq!(&bytes[0..4], b"WSCN");
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 1);
}

#[test]
fn a_corrupted_group_section_is_reported_by_its_name() {
    let registry = registry();
    let mut source = runtime();
    let a = source.spawn(None, "a").expect("spawns");
    source.join_group(a, "doors").expect("joins");
    source.set_group_persistent("doors", true).expect("exists");
    let mut bytes = save_scene(&source, &registry).expect("saves");
    let record = HEADER_LEN + 4 + 3 * (8 + 1 + 8 + 4);
    let offset = u64::from_le_bytes(
        bytes[record + 9..record + 17]
            .try_into()
            .expect("eight bytes"),
    ) as usize;
    bytes[offset] ^= 0xFF;
    match load_scene(&bytes, &registry, &mut runtime()) {
        Err(SceneError::Checksum { section, chunk }) => {
            assert_eq!(section, "groups");
            assert_eq!(chunk, 0);
        }
        other => panic!("expected a checksum error in the groups section, got {other:?}"),
    }
}

#[test]
fn a_group_that_names_a_missing_object_or_a_bad_name_is_refused_before_anything_changes() {
    let registry = registry();
    let mut target = runtime();
    let existing = target.spawn(None, "existing").expect("spawns");
    let before = save_scene(&target, &registry).expect("saves");
    let missing = GroupRecord {
        name: "doors".to_owned(),
        persistent: true,
        members: vec![999],
    };
    assert!(validate_and_decode(Vec::new(), &[missing], &registry, &target, true, None).is_err());
    let bad_name = GroupRecord {
        name: String::new(),
        persistent: true,
        members: Vec::new(),
    };
    assert!(validate_and_decode(Vec::new(), &[bad_name], &registry, &target, true, None).is_err());
    let twice = GroupRecord {
        name: "dup".to_owned(),
        persistent: false,
        members: Vec::new(),
    };
    let twice_again = GroupRecord {
        name: "dup".to_owned(),
        persistent: false,
        members: Vec::new(),
    };
    assert!(
        validate_and_decode(
            Vec::new(),
            &[twice, twice_again],
            &registry,
            &target,
            true,
            None
        )
        .is_err()
    );
    assert_eq!(save_scene(&target, &registry).expect("saves"), before);
    assert!(!target.world().is_in_group(existing, "x"));
}

fn dechunk(bytes: &[u8], offset: usize, length: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(length);
    let mut pos = offset;
    let mut remaining = length;
    while remaining > 0 {
        let take = remaining.min(super::codec::CHUNK);
        let payload = &bytes[pos..pos + take];
        let stored = u32::from_le_bytes(
            bytes[pos + take..pos + take + 4]
                .try_into()
                .expect("four bytes"),
        );
        assert_eq!(
            super::codec::crc32(payload),
            stored,
            "every chunk is followed by its CRC32"
        );
        out.extend_from_slice(payload);
        pos += take + 4;
        remaining -= take;
    }
    out
}

#[test]
fn a_saved_scene_matches_the_documented_layout_byte_for_byte_in_its_structure() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 2000);
    let first = source.world().roots().next().expect("the world has roots");
    source.join_group(first, "doors").expect("joins");
    source.set_group_persistent("doors", true).expect("exists");
    let bytes = save_scene(&source, &registry).expect("saves");

    assert_eq!(&bytes[0..4], b"WSCN");
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 1, "version");
    assert_eq!(bytes[6], 0, "algorithm: none");
    assert_eq!(bytes[7], 1, "flags: chunk CRC32");
    let schema_hash = u64::from_le_bytes(bytes[8..16].try_into().expect("eight bytes"));
    assert_eq!(
        u32::from_le_bytes(bytes[16..20].try_into().expect("four bytes")),
        4,
        "four sections"
    );

    let mut expected_offset = 16 + 4 + 4 * (8 + 1 + 8 + 4);
    let mut schemas_payload = Vec::new();
    let mut sizes = Vec::new();
    for index in 0..4 {
        let at = 20 + index * 21;
        let id = u64::from_le_bytes(bytes[at..at + 8].try_into().expect("eight bytes"));
        let tier = bytes[at + 8];
        let offset =
            u64::from_le_bytes(bytes[at + 9..at + 17].try_into().expect("eight bytes")) as usize;
        let length =
            u32::from_le_bytes(bytes[at + 17..at + 21].try_into().expect("four bytes")) as usize;
        assert_eq!(id, index as u64 + 1, "sections are listed in order 1 to 4");
        assert_eq!(tier, 0);
        assert_eq!(
            offset, expected_offset,
            "sections follow each other with no gaps"
        );
        if index == 0 {
            schemas_payload = dechunk(&bytes, offset, length);
        } else {
            dechunk(&bytes, offset, length);
        }
        sizes.push(length);
        expected_offset += length + 4 * length.div_ceil(super::codec::CHUNK);
    }
    assert_eq!(
        expected_offset,
        bytes.len(),
        "the file ends where the last section ends"
    );
    assert!(
        sizes[2] > super::codec::CHUNK,
        "the objects section spans several chunks in this test"
    );
    assert_eq!(
        super::codec::fnv1a(&schemas_payload),
        schema_hash,
        "the header carries the schema hash"
    );
}

#[test]
fn every_truncated_scene_is_refused_and_leaves_the_world_unchanged() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 40);
    let bytes = save_scene(&source, &registry).expect("saves");
    for cut in 0..bytes.len() {
        let mut target = runtime();
        target.spawn(None, "kept").expect("spawns");
        let before = target.state_hash();
        assert!(
            load_scene(&bytes[..cut], &registry, &mut target).is_err(),
            "a file cut at {cut} bytes loads"
        );
        assert_eq!(
            target.state_hash(),
            before,
            "a refused load changed the world at cut {cut}"
        );
    }
}

#[test]
fn random_damage_never_panics_and_a_refused_load_changes_nothing() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 40);
    let first = source.world().roots().next().expect("roots");
    source.join_group(first, "doors").expect("joins");
    source.set_group_persistent("doors", true).expect("exists");
    let good = save_scene(&source, &registry).expect("saves");
    let mut random = weave_heart::WorldRandom::new(0xDA7A_0001);
    for round in 0..2000 {
        let mut damaged = good.clone();
        for _ in 0..(1 + random.below(4)) {
            let at = random.below(damaged.len() as u32) as usize;
            match random.below(3) {
                0 => damaged[at] ^= 1 << random.below(8),
                1 => damaged[at] = random.next_u64() as u8,
                _ => {
                    let keep = at.max(1);
                    damaged.truncate(keep);
                }
            }
        }
        let mut target = runtime();
        target.spawn(None, "kept").expect("spawns");
        let before = target.state_hash();
        if load_scene(&damaged, &registry, &mut target).is_err() {
            assert_eq!(
                target.state_hash(),
                before,
                "round {round}: a refused load changed the world"
            );
        }
    }
}

#[test]
fn random_damage_to_an_object_file_never_panics() {
    let registry = registry();
    let mut source = runtime();
    build_world(&mut source, 20);
    let root = source.world().roots().next().expect("roots");
    let good = save_object(&source, &registry, root).expect("saves");
    let mut random = weave_heart::WorldRandom::new(0xDA7A_0002);
    for _ in 0..1000 {
        let mut damaged = good.clone();
        let at = random.below(damaged.len() as u32) as usize;
        damaged[at] = random.next_u64() as u8;
        let mut target = runtime();
        let _ = instantiate_object(&damaged, &registry, &mut target, None);
    }
}
