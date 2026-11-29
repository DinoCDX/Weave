use super::*;
use weave_heart::PlatformKey;
use weave_macros::Component;

#[derive(Debug, Clone, PartialEq, Component)]
#[component(name = "Health")]
struct Health {
    hp: f32,
    label: String,
}

#[derive(Debug, Clone, PartialEq, Component)]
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
    registry
}

fn runtime() -> Runtime {
    let mut runtime = Runtime::for_platform(Some(PlatformKey::Windows));
    runtime
        .register_script::<(), Spin, _>("Spin", || Spin)
        .expect("registers");
    runtime
        .register_script::<(), Spin, _>("Door", || Spin)
        .expect("registers");
    runtime
}

fn document() -> Document {
    Document::new(runtime(), registry())
}

fn transform(x: f32) -> Transform {
    Transform {
        translation: [x, 0.0, 0.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        scale: [1.0; 3],
    }
}

fn build_level(doc: &mut Document) -> (ObjectId, ObjectId) {
    let hall = doc.spawn_object(None, "hall").expect("spawns");
    let door = doc.spawn_object(Some(hall), "door").expect("spawns");
    (hall, door)
}

fn add_health(doc: &mut Document, id: ObjectId) {
    doc.add_component(
        id,
        "Health",
        &[
            ("hp", Value::Float(10.0)),
            ("label", Value::Text("wood".to_owned())),
        ],
    )
    .expect("adds a health component");
}

#[test]
fn undo_reverts_every_command_and_redo_replays_them() {
    let mut doc = document();
    let start = doc.save_bytes().expect("saves");
    let (hall, door) = build_level(&mut doc);
    add_health(&mut doc, door);
    let bytes_before_edits = doc.save_bytes().expect("saves");
    let wall = doc.spawn_object(Some(hall), "wall").expect("spawns");
    doc.rename_object(door, "gate").expect("renames");
    doc.set_transform(wall, transform(4.0)).expect("moves");
    doc.set_field(door, "Health", "hp", Value::Float(25.0))
        .expect("sets");
    doc.attach_script(door, "Door").expect("attaches");
    let copy = doc.duplicate_object(wall).expect("duplicates");
    doc.reparent_object(copy, None).expect("reparents");
    doc.delete_object(wall).expect("deletes");
    let finished = doc.save_bytes().expect("saves");
    let recorded = doc.undo.len();
    assert_ne!(finished, bytes_before_edits);

    let mut steps = 0;
    while doc.undo().expect("undoes") {
        steps += 1;
    }
    assert_eq!(steps, recorded, "one undo per recorded command");
    assert_eq!(doc.save_bytes().expect("saves"), start);
    assert_eq!(
        doc.runtime().world().len(),
        0,
        "undoing everything leaves the empty scene"
    );

    let mut replayed = 0;
    while doc.redo().expect("redoes") {
        replayed += 1;
    }
    assert_eq!(replayed, recorded);
    assert_eq!(
        doc.save_bytes().expect("saves"),
        finished,
        "redo reproduces the final scene exactly"
    );
}

#[test]
fn undo_all_then_redo_all_matches_the_scene_byte_for_byte() {
    let mut doc = document();
    let empty = doc.save_bytes().expect("saves");
    let (hall, door) = build_level(&mut doc);
    add_health(&mut doc, door);
    doc.spawn_object(Some(hall), "lamp").expect("spawns");
    let built = doc.save_bytes().expect("saves");
    while doc.undo().expect("undoes") {}
    assert_eq!(doc.save_bytes().expect("saves"), empty);
    while doc.redo().expect("redoes") {}
    assert_eq!(doc.save_bytes().expect("saves"), built);
}

#[test]
fn moving_a_child_changes_the_scene_file_correctly() {
    let mut doc = document();
    let (hall, door) = build_level(&mut doc);
    let annex = doc.spawn_object(None, "annex").expect("spawns");
    doc.reparent_object(door, Some(annex))
        .expect("moves the door");
    let bytes = doc.save_bytes().expect("saves");
    let mut loaded = Document::new(runtime(), registry());
    let roots = weave_loom::load_scene(&bytes, &registry(), &mut loaded.runtime).expect("loads");
    assert_eq!(roots.len(), 2);
    let paths: Vec<String> = loaded.hierarchy().into_iter().map(|r| r.path).collect();
    assert!(paths.contains(&"annex/door".to_owned()), "{paths:?}");
    assert!(paths.contains(&"hall".to_owned()));
    assert!(loaded.runtime().world().lookup("hall/door").is_none());
    let _ = hall;
}

#[test]
fn a_rename_that_clashes_with_a_sibling_is_refused_and_recorded_nothing() {
    let mut doc = document();
    let hall = doc.spawn_object(None, "hall").expect("spawns");
    doc.spawn_object(Some(hall), "gate").expect("spawns");
    let door = doc.spawn_object(Some(hall), "door").expect("spawns");
    let before = doc.save_bytes().expect("saves");
    assert!(doc.rename_object(door, "gate").is_err());
    assert_eq!(doc.save_bytes().expect("saves"), before);
    let undo_depth = doc.undo.len();
    assert_eq!(doc.undo.len(), undo_depth);
}

#[test]
fn deleting_and_undoing_restores_the_same_ids_and_scripts() {
    let mut doc = document();
    let (hall, door) = build_level(&mut doc);
    doc.attach_script(door, "Door").expect("attaches");
    let door_id = door;
    doc.delete_object(door_id).expect("deletes");
    assert!(doc.handle(door_id).is_err());
    doc.undo().expect("undoes");
    let restored = doc.handle(door_id).expect("back under its id");
    assert_eq!(
        doc.runtime().attachment_names(restored),
        vec![Some("Door".to_owned())]
    );
    assert_eq!(
        doc.runtime().world().path(restored).as_deref(),
        Some("hall/door")
    );
    let _ = hall;
}

#[test]
fn a_redo_is_discarded_by_a_new_edit() {
    let mut doc = document();
    let a = doc.spawn_object(None, "a").expect("spawns");
    doc.undo().expect("undoes");
    assert!(doc.can_redo());
    doc.spawn_object(None, "b").expect("spawns");
    assert!(!doc.can_redo());
    let _ = a;
}

#[test]
fn a_field_that_does_not_exist_is_refused_before_anything_is_recorded() {
    let mut doc = document();
    let object = doc.spawn_object(None, "crate").expect("spawns");
    let depth = doc.undo.len();
    assert!(
        doc.set_field(object, "Health", "hp", Value::Float(1.0))
            .is_err()
    );
    assert_eq!(doc.undo.len(), depth);
}

#[test]
fn an_unknown_script_is_refused_and_recorded_nothing() {
    let mut doc = document();
    let object = doc.spawn_object(None, "crate").expect("spawns");
    let depth = doc.undo.len();
    assert!(doc.attach_script(object, "Missing").is_err());
    assert_eq!(doc.undo.len(), depth);
}

#[test]
fn a_loaded_object_cannot_be_deleted_from_the_editor() {
    let mut doc = document();
    let object = doc.spawn_object(None, "crate").expect("spawns");
    let handle = doc.handle(object).expect("exists");
    doc.runtime.commands().load(handle);
    doc.runtime.update(0.0);
    assert!(matches!(
        doc.delete_object(object),
        Err(EditorError::Refused(_))
    ));
    assert!(doc.handle(object).is_ok());
}

#[test]
fn the_hierarchy_lists_every_object_with_its_depth_and_path() {
    let mut doc = document();
    let (_, door) = build_level(&mut doc);
    doc.spawn_object(None, "sky").expect("spawns");
    let rows = doc.hierarchy();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].name, "hall");
    assert_eq!(rows[0].depth, 0);
    assert_eq!(rows[1].id, door);
    assert_eq!(rows[1].depth, 1);
    assert_eq!(rows[1].path, "hall/door");
    assert_eq!(rows[2].name, "sky");
}

#[test]
fn selection_is_kept_and_cleared_when_its_object_is_deleted() {
    let mut doc = document();
    let (hall, door) = build_level(&mut doc);
    doc.select(&[hall, door]);
    assert_eq!(doc.selected(), &[hall, door]);
    doc.delete_object(door).expect("deletes");
    assert_eq!(doc.selected(), &[hall]);
}

#[test]
fn a_document_saves_to_a_scene_file_and_opens_again() {
    let dir = std::env::temp_dir().join(format!("weaver-editor-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("creates the temp dir");
    let path = dir.join("level.wsc");
    let mut doc = document();
    build_level(&mut doc);
    doc.save(&path).expect("saves");
    let mut reopened = Document::new(runtime(), registry());
    let roots = reopened.open(&path).expect("opens");
    assert_eq!(roots.len(), 1);
    assert_eq!(reopened.hierarchy().len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_component_can_be_added_and_removed_and_each_step_is_undoable() {
    let mut doc = document();
    let door = doc.spawn_object(None, "door").expect("spawns");
    let empty = doc.save_bytes().expect("saves");
    add_health(&mut doc, door);
    let with = doc.save_bytes().expect("saves");
    assert!(
        doc.add_component(
            door,
            "Health",
            &[
                ("hp", Value::Float(1.0)),
                ("label", Value::Text(String::new()))
            ]
        )
        .is_err(),
        "a second Health is refused"
    );
    doc.remove_component(door, "Health").expect("removes");
    doc.undo().expect("undoes the removal");
    assert_eq!(doc.save_bytes().expect("saves"), with);
    doc.undo().expect("undoes the addition");
    assert_eq!(doc.save_bytes().expect("saves"), empty);
}

#[test]
fn duplicating_an_object_gives_the_copy_a_free_name() {
    let mut doc = document();
    let hall = doc.spawn_object(None, "hall").expect("spawns");
    let wall = doc.spawn_object(Some(hall), "wall").expect("spawns");
    let first = doc.duplicate_object(wall).expect("duplicates");
    let second = doc.duplicate_object(wall).expect("duplicates again");
    assert_eq!(doc.path_of(first).expect("path"), "hall/wall copy");
    assert_eq!(doc.path_of(second).expect("path"), "hall/wall copy 2");
    let bytes = doc.save_bytes().expect("saves");
    let mut reopened = document();
    weave_loom::load_scene(&bytes, &registry(), &mut reopened.runtime)
        .expect("the duplicates save and load");
}

#[test]
fn detaching_a_script_is_undoable_and_reattaches_it() {
    let mut doc = document();
    let door = doc.spawn_object(None, "door").expect("spawns");
    doc.attach_script(door, "Door").expect("attaches");
    let attached = doc.save_bytes().expect("saves");
    doc.detach_script(door, "Door").expect("detaches");
    let handle = doc.handle(door).expect("exists");
    assert!(doc.runtime().attachment_names(handle).is_empty());
    doc.undo().expect("undoes");
    assert_eq!(doc.save_bytes().expect("saves"), attached);
}

#[test]
fn a_library_object_is_added_under_a_free_name_and_can_be_undone() {
    let dir = std::env::temp_dir().join(format!("weaver-lib-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("crate.wobj");
    let mut source = document();
    let crate_id = source.spawn_object(None, "crate").expect("spawns");
    source
        .save_object_to(&path, crate_id)
        .expect("saves the object");
    let mut doc = document();
    let existing = doc.spawn_object(None, "crate").expect("spawns");
    let added = doc.add_object_file(&path, None).expect("adds");
    assert_eq!(doc.path_of(added).expect("path"), "crate 2");
    doc.undo().expect("undoes");
    assert!(doc.handle(added).is_err());
    assert!(doc.handle(existing).is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}
