use virelai_editor::interaction::*;
use virelai_editor::viewport::*;
use virelai_scene::room::*;

fn test_room() -> RoomDef {
    RoomDef {
        id: "test".into(),
        background_color: (0.0, 0.0, 0.0, 1.0),
        layers: vec![],
        walk_areas: vec![WalkAreaDef {
            id: "floor".into(),
            polygon: vec![(0.0, 0.0), (100.0, 0.0), (100.0, 80.0), (0.0, 80.0)],
        }],
        walkbehinds: vec![],
        hotspots: vec![HotspotDef {
            id: "lamp".into(),
            name: "Lamp".into(),
            region: (10.0, 20.0, 30.0, 40.0),
            walk_to: None,
            actions: Default::default(),
            dialog_ref: None,
            pickup_item: None,
            visible_when: vec![],
            interactable_when: vec![],
            script_hooks: None,
        }],
        exits: vec![ExitDef {
            id: "door".into(),
            target_room: "hall".into(),
            region: (80.0, 10.0, 20.0, 60.0),
            transition: "fade".into(),
        }],
        music: None,
    }
}

// --- Coordinate conversion tests (Task 8) ---

#[test]
fn screen_to_world_identity() {
    let world = screen_to_world((100.0, 50.0), (0.0, 0.0), 1.0, (0.0, 0.0));
    assert!((world.0 - 100.0).abs() < 0.01);
    assert!((world.1 - 50.0).abs() < 0.01);
}

#[test]
fn screen_to_world_with_zoom() {
    let world = screen_to_world((200.0, 100.0), (0.0, 0.0), 2.0, (0.0, 0.0));
    assert!((world.0 - 100.0).abs() < 0.01);
    assert!((world.1 - 50.0).abs() < 0.01);
}

#[test]
fn screen_to_world_with_camera_offset() {
    let world = screen_to_world((100.0, 70.0), (0.0, 0.0), 1.0, (50.0, 30.0));
    assert!((world.0 - 150.0).abs() < 0.01);
    assert!((world.1 - 100.0).abs() < 0.01);
}

#[test]
fn round_trip_conversion() {
    let original = (123.4, 567.8);
    let viewport_offset = (20.0, 40.0);
    let zoom = 1.5;
    let camera = (100.0, 200.0);
    let screen = world_to_screen(original, viewport_offset, zoom, camera);
    let back = screen_to_world(screen, viewport_offset, zoom, camera);
    assert!((back.0 - original.0).abs() < 0.01);
    assert!((back.1 - original.1).abs() < 0.01);
}

#[test]
fn world_to_screen_with_viewport_offset() {
    let screen = world_to_screen((50.0, 30.0), (10.0, 20.0), 1.0, (0.0, 0.0));
    assert!((screen.0 - 60.0).abs() < 0.01);
    assert!((screen.1 - 50.0).abs() < 0.01);
}

// --- Entity hit testing tests (Task 9) ---

#[test]
fn hotspot_hit_inside() {
    let room = test_room();
    assert_eq!(hotspot_at_point(&room, (25.0, 40.0)), Some("lamp".into()));
}

#[test]
fn hotspot_hit_outside() {
    let room = test_room();
    assert_eq!(hotspot_at_point(&room, (0.0, 0.0)), None);
}

#[test]
fn hotspot_hit_on_edge() {
    let room = test_room();
    // Top-left corner of region (10, 20, 30, 40) -> point (10, 20) is on edge
    assert_eq!(hotspot_at_point(&room, (10.0, 20.0)), Some("lamp".into()));
}

#[test]
fn exit_hit_inside() {
    let room = test_room();
    assert_eq!(exit_at_point(&room, (90.0, 30.0)), Some("door".into()));
}

#[test]
fn exit_hit_outside() {
    let room = test_room();
    assert_eq!(exit_at_point(&room, (50.0, 50.0)), None);
}

#[test]
fn walkarea_hit_inside() {
    let room = test_room();
    assert_eq!(
        walkarea_at_point(&room, (50.0, 40.0)),
        Some("floor".into())
    );
}

#[test]
fn walkarea_hit_outside() {
    let room = test_room();
    assert_eq!(walkarea_at_point(&room, (150.0, 150.0)), None);
}

#[test]
fn entity_at_point_priority() {
    let room = test_room();
    // Point (25, 40) is inside both the hotspot and the walk area.
    // Hotspot should have priority.
    let result = entity_at_point(&room, (25.0, 40.0));
    assert!(matches!(
        result,
        Some(virelai_editor::state::SelectedEntity::Hotspot(ref id)) if id == "lamp"
    ));
}
