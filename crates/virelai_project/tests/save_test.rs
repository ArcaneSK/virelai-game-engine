use std::collections::HashMap;
use virelai_project::save::*;

fn make_test_save() -> SaveData {
    let mut flags = HashMap::new();
    flags.insert("has_key".into(), true);
    flags.insert("talked_to_guard".into(), false);
    SaveData {
        meta: SaveMeta {
            slot: 0,
            timestamp: "2026-04-12T10:00:00Z".into(),
            game_version: "0.1.0".into(),
            engine_version: "0.1.0".into(),
        },
        current_room_id: "tavern".into(),
        player_position: (100.0, 200.0),
        flags,
        inventory: vec!["rusty_key".into(), "oil_can".into()],
    }
}

#[test]
fn round_trip_uncompressed() {
    let dir = std::env::temp_dir().join("virelai_save_test_uncompressed");
    let _ = std::fs::create_dir_all(&dir);
    let data = make_test_save();
    SaveManager::save(0, &data, &dir, false).expect("save failed");
    let loaded = SaveManager::load(0, &dir).expect("load failed");
    assert_eq!(loaded.current_room_id, "tavern");
    assert_eq!(loaded.player_position, (100.0, 200.0));
    assert_eq!(loaded.flags.get("has_key"), Some(&true));
    assert_eq!(loaded.inventory, vec!["rusty_key", "oil_can"]);
    assert_eq!(loaded.meta.slot, 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn round_trip_compressed() {
    let dir = std::env::temp_dir().join("virelai_save_test_compressed");
    let _ = std::fs::create_dir_all(&dir);
    let data = make_test_save();
    SaveManager::save(1, &data, &dir, true).expect("save failed");
    let loaded = SaveManager::load(1, &dir).expect("load failed");
    assert_eq!(loaded.current_room_id, "tavern");
    assert_eq!(loaded.inventory, vec!["rusty_key", "oil_can"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn list_saves() {
    let dir = std::env::temp_dir().join("virelai_save_test_list");
    let _ = std::fs::create_dir_all(&dir);
    let data = make_test_save();
    SaveManager::save(0, &data, &dir, false).unwrap();
    SaveManager::save(2, &data, &dir, false).unwrap();
    let slots = SaveManager::list_saves(&dir);
    let existing: Vec<_> = slots.iter().filter(|s| s.exists).collect();
    assert_eq!(existing.len(), 2);
    assert!(existing.iter().any(|s| s.slot == 0));
    assert!(existing.iter().any(|s| s.slot == 2));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn auto_detect_format() {
    // Save compressed, then rename to test auto-detection
    let dir = std::env::temp_dir().join("virelai_save_test_autodetect");
    let _ = std::fs::create_dir_all(&dir);
    let data = make_test_save();
    // Save compressed (creates .ron.zst)
    SaveManager::save(3, &data, &dir, true).unwrap();
    let loaded = SaveManager::load(3, &dir).unwrap();
    assert_eq!(loaded.current_room_id, "tavern");
    // Save uncompressed (creates .ron)
    SaveManager::save(4, &data, &dir, false).unwrap();
    let loaded = SaveManager::load(4, &dir).unwrap();
    assert_eq!(loaded.current_room_id, "tavern");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn delete_save() {
    let dir = std::env::temp_dir().join("virelai_save_test_delete");
    let _ = std::fs::create_dir_all(&dir);
    let data = make_test_save();
    SaveManager::save(5, &data, &dir, false).unwrap();
    assert!(SaveManager::load(5, &dir).is_ok());
    SaveManager::delete(5, &dir).unwrap();
    assert!(SaveManager::load(5, &dir).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
