use virelai_scene::scene_manager::SceneManager;
use virelai_scene::room::RoomDef;

const ROOM_A: &str = r#"(
    id: "room_a",
    background_color: (0.5, 0.0, 0.0, 1.0),
    layers: [],
    walk_areas: [(id: "main", polygon: [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)])],
    walkbehinds: [],
    hotspots: [],
    exits: [(id: "to_b", target_room: "room_b", region: (90.0, 0.0, 10.0, 100.0), transition: "fade")],
    music: None,
)"#;

const ROOM_B: &str = r#"(
    id: "room_b",
    background_color: (0.0, 0.0, 0.5, 1.0),
    layers: [],
    walk_areas: [(id: "main", polygon: [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)])],
    walkbehinds: [],
    hotspots: [],
    exits: [(id: "to_a", target_room: "room_a", region: (0.0, 0.0, 10.0, 100.0), transition: "fade")],
    music: None,
)"#;

#[test]
fn load_room_from_ron_string() {
    let mut mgr = SceneManager::new();
    mgr.load_room_from_ron(ROOM_A).unwrap();
    assert!(mgr.has_room("room_a"));
}

#[test]
fn set_current_room() {
    let mut mgr = SceneManager::new();
    mgr.load_room_from_ron(ROOM_A).unwrap();
    assert!(mgr.set_current_room("room_a"));
    assert_eq!(mgr.current_room_id(), Some("room_a"));
}

#[test]
fn current_room_returns_def() {
    let mut mgr = SceneManager::new();
    mgr.load_room_from_ron(ROOM_A).unwrap();
    mgr.set_current_room("room_a");
    let room = mgr.current_room().unwrap();
    assert_eq!(room.id, "room_a");
    assert_eq!(room.exits.len(), 1);
}

#[test]
fn switch_rooms() {
    let mut mgr = SceneManager::new();
    mgr.load_room_from_ron(ROOM_A).unwrap();
    mgr.load_room_from_ron(ROOM_B).unwrap();
    mgr.set_current_room("room_a");
    assert_eq!(mgr.current_room_id(), Some("room_a"));
    mgr.set_current_room("room_b");
    assert_eq!(mgr.current_room_id(), Some("room_b"));
}

#[test]
fn set_nonexistent_room_returns_false() {
    let mut mgr = SceneManager::new();
    assert!(!mgr.set_current_room("missing"));
    assert_eq!(mgr.current_room_id(), None);
}

#[test]
fn room_count() {
    let mut mgr = SceneManager::new();
    assert_eq!(mgr.room_count(), 0);
    mgr.load_room_from_ron(ROOM_A).unwrap();
    assert_eq!(mgr.room_count(), 1);
    mgr.load_room_from_ron(ROOM_B).unwrap();
    assert_eq!(mgr.room_count(), 2);
}

#[test]
fn get_room_by_id() {
    let mut mgr = SceneManager::new();
    mgr.load_room_from_ron(ROOM_A).unwrap();
    let room = mgr.room("room_a").unwrap();
    assert_eq!(room.walk_areas.len(), 1);
}
