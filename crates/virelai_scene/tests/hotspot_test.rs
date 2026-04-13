use std::collections::HashMap;
use virelai_core::{Rect, Vector2};
use virelai_scene::hotspot::{Hotspot, HotspotMap};

fn test_hotspots() -> Vec<Hotspot> {
    vec![
        Hotspot {
            id: "door".to_string(),
            name: "Wooden Door".to_string(),
            region: Rect::new(100.0, 200.0, 80.0, 150.0),
            walk_to: Some(Vector2::new(140.0, 350.0)),
            actions: HashMap::from([
                ("look".to_string(), "A sturdy wooden door.".to_string()),
                ("interact".to_string(), "It's locked.".to_string()),
            ]),
            dialog_ref: None,
            pickup_item: None,
            visible_when: vec![],
            interactable_when: vec![],
            script_hooks: None,
        },
        Hotspot {
            id: "lamp".to_string(),
            name: "Oil Lamp".to_string(),
            region: Rect::new(300.0, 100.0, 40.0, 60.0),
            walk_to: None,
            actions: HashMap::from([
                ("look".to_string(), "A flickering lamp.".to_string()),
            ]),
            dialog_ref: None,
            pickup_item: None,
            visible_when: vec![],
            interactable_when: vec![],
            script_hooks: None,
        },
    ]
}

#[test]
fn create_hotspot_map() {
    let map = HotspotMap::new(test_hotspots());
    assert_eq!(map.len(), 2);
}

#[test]
fn hotspot_at_point_inside() {
    let map = HotspotMap::new(test_hotspots());
    let hit = map.hotspot_at(Vector2::new(140.0, 250.0));
    assert!(hit.is_some());
    assert_eq!(hit.unwrap().id, "door");
}

#[test]
fn hotspot_at_point_outside() {
    let map = HotspotMap::new(test_hotspots());
    let hit = map.hotspot_at(Vector2::new(500.0, 500.0));
    assert!(hit.is_none());
}

#[test]
fn hotspot_at_second_hotspot() {
    let map = HotspotMap::new(test_hotspots());
    let hit = map.hotspot_at(Vector2::new(320.0, 130.0));
    assert!(hit.is_some());
    assert_eq!(hit.unwrap().id, "lamp");
}

#[test]
fn hotspot_by_id() {
    let map = HotspotMap::new(test_hotspots());
    let hs = map.by_id("door");
    assert!(hs.is_some());
    assert_eq!(hs.unwrap().name, "Wooden Door");
}

#[test]
fn hotspot_by_id_missing() {
    let map = HotspotMap::new(test_hotspots());
    assert!(map.by_id("nonexistent").is_none());
}

#[test]
fn hotspot_action_lookup() {
    let map = HotspotMap::new(test_hotspots());
    let hs = map.by_id("door").unwrap();
    assert_eq!(hs.actions.get("interact").unwrap(), "It's locked.");
    assert!(hs.actions.get("use").is_none());
}

#[test]
fn hotspot_walk_to() {
    let map = HotspotMap::new(test_hotspots());
    let door = map.by_id("door").unwrap();
    assert_eq!(door.walk_to, Some(Vector2::new(140.0, 350.0)));
    let lamp = map.by_id("lamp").unwrap();
    assert_eq!(lamp.walk_to, None);
}
