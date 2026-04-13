use std::collections::HashMap;

use virelai_editor::state::SelectedEntity;
use virelai_editor::undo::*;
use virelai_scene::room::*;

fn test_room() -> RoomDef {
    RoomDef {
        id: "test".into(),
        background_color: (0.0, 0.0, 0.0, 1.0),
        layers: vec![
            LayerDef {
                image: "bg.png".into(),
                scroll_factor: 1.0,
                depth: 0.0,
            },
            LayerDef {
                image: "fg.png".into(),
                scroll_factor: 1.0,
                depth: 1.0,
            },
        ],
        walk_areas: vec![WalkAreaDef {
            id: "floor".into(),
            polygon: vec![(0.0, 0.0), (100.0, 0.0), (100.0, 80.0), (0.0, 80.0)],
        }],
        walkbehinds: vec![],
        hotspots: vec![HotspotDef {
            id: "lamp".into(),
            name: "Old Lamp".into(),
            region: (10.0, 20.0, 30.0, 40.0),
            walk_to: Some((25.0, 60.0)),
            actions: [("look".into(), "A dusty lamp.".into())].into(),
            dialog_ref: None,
            pickup_item: None,
            visible_when: vec![],
            interactable_when: vec![],
            script_hooks: None,
        }],
        exits: vec![ExitDef {
            id: "door".into(),
            target_room: "hallway".into(),
            region: (90.0, 10.0, 10.0, 60.0),
            transition: "fade".into(),
        }],
        music: None,
    }
}

#[test]
fn apply_move_entity() {
    let mut room = test_room();
    let mut history = UndoHistory::new();
    let cmd = EditCommand::MoveEntity {
        entity: SelectedEntity::Hotspot("lamp".into()),
        old_pos: (10.0, 20.0),
        new_pos: (50.0, 60.0),
    };
    UndoHistory::apply(&mut history, cmd, &mut room);
    assert_eq!(room.hotspots[0].region.0, 50.0);
    assert_eq!(room.hotspots[0].region.1, 60.0);
}

#[test]
fn undo_move_entity() {
    let mut room = test_room();
    let mut history = UndoHistory::new();
    let cmd = EditCommand::MoveEntity {
        entity: SelectedEntity::Hotspot("lamp".into()),
        old_pos: (10.0, 20.0),
        new_pos: (50.0, 60.0),
    };
    UndoHistory::apply(&mut history, cmd, &mut room);
    assert!(UndoHistory::undo(&mut history, &mut room));
    assert_eq!(room.hotspots[0].region.0, 10.0);
    assert_eq!(room.hotspots[0].region.1, 20.0);
}

#[test]
fn redo_after_undo() {
    let mut room = test_room();
    let mut history = UndoHistory::new();
    let cmd = EditCommand::MoveEntity {
        entity: SelectedEntity::Hotspot("lamp".into()),
        old_pos: (10.0, 20.0),
        new_pos: (50.0, 60.0),
    };
    UndoHistory::apply(&mut history, cmd, &mut room);
    UndoHistory::undo(&mut history, &mut room);
    assert!(UndoHistory::redo(&mut history, &mut room));
    assert_eq!(room.hotspots[0].region.0, 50.0);
    assert_eq!(room.hotspots[0].region.1, 60.0);
}

#[test]
fn redo_cleared_on_new_edit() {
    let mut room = test_room();
    let mut history = UndoHistory::new();
    let cmd = EditCommand::MoveEntity {
        entity: SelectedEntity::Hotspot("lamp".into()),
        old_pos: (10.0, 20.0),
        new_pos: (50.0, 60.0),
    };
    UndoHistory::apply(&mut history, cmd, &mut room);
    UndoHistory::undo(&mut history, &mut room);
    assert!(history.can_redo());

    // New edit clears redo stack
    let cmd2 = EditCommand::MoveEntity {
        entity: SelectedEntity::Hotspot("lamp".into()),
        old_pos: (10.0, 20.0),
        new_pos: (70.0, 80.0),
    };
    UndoHistory::apply(&mut history, cmd2, &mut room);
    assert!(!history.can_redo());
}

#[test]
fn add_delete_hotspot_round_trip() {
    let mut room = test_room();
    let mut history = UndoHistory::new();
    let new_hotspot = HotspotDef {
        id: "vase".into(),
        name: "Vase".into(),
        region: (50.0, 50.0, 20.0, 30.0),
        walk_to: None,
        actions: HashMap::new(),
        dialog_ref: None,
        pickup_item: None,
        visible_when: vec![],
        interactable_when: vec![],
        script_hooks: None,
    };

    let cmd = EditCommand::AddHotspot {
        index: 1,
        hotspot: new_hotspot.clone(),
    };
    UndoHistory::apply(&mut history, cmd, &mut room);
    assert_eq!(room.hotspots.len(), 2);
    assert_eq!(room.hotspots[1].id, "vase");

    // Undo removes it
    UndoHistory::undo(&mut history, &mut room);
    assert_eq!(room.hotspots.len(), 1);
    assert_eq!(room.hotspots[0].id, "lamp");

    // Redo adds it back
    UndoHistory::redo(&mut history, &mut room);
    assert_eq!(room.hotspots.len(), 2);
    assert_eq!(room.hotspots[1].id, "vase");
}

#[test]
fn modify_string_field() {
    let mut room = test_room();
    let mut history = UndoHistory::new();
    let cmd = EditCommand::ModifyStringField {
        entity: SelectedEntity::Hotspot("lamp".into()),
        field: "name",
        old_value: "Old Lamp".into(),
        new_value: "Shiny Lamp".into(),
    };
    UndoHistory::apply(&mut history, cmd, &mut room);
    assert_eq!(room.hotspots[0].name, "Shiny Lamp");

    UndoHistory::undo(&mut history, &mut room);
    assert_eq!(room.hotspots[0].name, "Old Lamp");
}

#[test]
fn reorder_layer() {
    let mut room = test_room();
    let mut history = UndoHistory::new();
    assert_eq!(room.layers[0].image, "bg.png");
    assert_eq!(room.layers[1].image, "fg.png");

    let cmd = EditCommand::ReorderLayer {
        old_index: 0,
        new_index: 1,
    };
    UndoHistory::apply(&mut history, cmd, &mut room);
    assert_eq!(room.layers[0].image, "fg.png");
    assert_eq!(room.layers[1].image, "bg.png");

    UndoHistory::undo(&mut history, &mut room);
    assert_eq!(room.layers[0].image, "bg.png");
    assert_eq!(room.layers[1].image, "fg.png");
}
