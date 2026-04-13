use virelai_script::api::EngineContextSnapshot;
use virelai_script::actions::ScriptAction;

#[test]
fn snapshot_flags_read() {
    let snap = EngineContextSnapshot {
        flags: vec![("has_key".into(), true), ("door_open".into(), false)],
        inventory: vec!["sword".into()],
        dialog_active: false,
        dialog_node: None,
        current_room: "tavern".into(),
        hotspots: vec![("door".into(), "Wooden Door".into())],
        camera_position: (0.0, 0.0),
        animation_state: "idle".into(),
        player_position: (100.0, 200.0),
    };
    assert_eq!(snap.get_flag("has_key"), Some(true));
    assert_eq!(snap.get_flag("unknown"), None);
}

#[test]
fn snapshot_inventory_read() {
    let snap = EngineContextSnapshot {
        flags: vec![],
        inventory: vec!["sword".into(), "shield".into()],
        dialog_active: false,
        dialog_node: None,
        current_room: "tavern".into(),
        hotspots: vec![],
        camera_position: (0.0, 0.0),
        animation_state: "idle".into(),
        player_position: (100.0, 200.0),
    };
    assert!(snap.has_item("sword"));
    assert!(!snap.has_item("potion"));
    assert_eq!(snap.inventory.len(), 2);
}

#[test]
fn action_buffer_collects_writes() {
    let mut buffer: Vec<ScriptAction> = Vec::new();
    buffer.push(ScriptAction::SetFlag { key: "test".into(), value: true });
    buffer.push(ScriptAction::AddItem { item_id: "key".into() });
    assert_eq!(buffer.len(), 2);
}
