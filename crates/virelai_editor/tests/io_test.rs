use std::path::PathBuf;

use virelai_editor::io::*;

#[test]
fn new_room_has_defaults() {
    let room = new_room("my_room");
    assert_eq!(room.id, "my_room");
    assert!(room.layers.is_empty());
    assert!(room.hotspots.is_empty());
    assert!(room.exits.is_empty());
    assert!(room.walk_areas.is_empty());
    assert_eq!(room.background_color, (0.2, 0.2, 0.3, 1.0));
}

#[test]
fn save_and_load_round_trip() {
    let room = new_room("test");
    let dir = std::env::temp_dir().join("virelai_editor_io_test");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("test.ron");
    save_room(&room, &path).unwrap();
    let loaded = load_room(&path).unwrap();
    assert_eq!(loaded.id, "test");
    assert_eq!(loaded.background_color, (0.2, 0.2, 0.3, 1.0));
    assert!(loaded.layers.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn load_nonexistent_file_returns_error() {
    let result = load_room(&PathBuf::from("/nonexistent/room.ron"));
    assert!(result.is_err());
}
