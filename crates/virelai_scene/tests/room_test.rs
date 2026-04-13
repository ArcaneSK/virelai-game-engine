use virelai_scene::room::RoomDef;

const SAMPLE_ROOM: &str = r#"(
    id: "tavern",
    background_color: (0.3, 0.2, 0.15, 1.0),
    layers: [],
    walk_areas: [
        (
            id: "main",
            polygon: [(100.0, 400.0), (700.0, 400.0), (700.0, 600.0), (100.0, 600.0)],
        ),
    ],
    walkbehinds: [],
    hotspots: [
        (
            id: "barrel",
            name: "Old Barrel",
            region: (200.0, 350.0, 80.0, 100.0),
            walk_to: Some((240.0, 450.0)),
            actions: {"look": "A dusty old barrel."},
        ),
    ],
    exits: [
        (
            id: "to_street",
            target_room: "street",
            region: (700.0, 400.0, 50.0, 200.0),
            transition: "fade",
        ),
    ],
    music: None,
)"#;

#[test]
fn parse_room_from_ron() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).expect("Failed to parse RON");
    assert_eq!(room.id, "tavern");
}

#[test]
fn room_has_background_color() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    assert!((room.background_color.0 - 0.3).abs() < 0.01);
}

#[test]
fn room_has_walk_area() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    assert_eq!(room.walk_areas.len(), 1);
    assert_eq!(room.walk_areas[0].id, "main");
    assert_eq!(room.walk_areas[0].polygon.len(), 4);
}

#[test]
fn room_has_hotspot() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    assert_eq!(room.hotspots.len(), 1);
    assert_eq!(room.hotspots[0].id, "barrel");
    assert_eq!(room.hotspots[0].name, "Old Barrel");
    assert_eq!(room.hotspots[0].walk_to, Some((240.0, 450.0)));
}

#[test]
fn hotspot_has_actions() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    let hotspot = &room.hotspots[0];
    assert_eq!(hotspot.actions.get("look").unwrap(), "A dusty old barrel.");
}

#[test]
fn room_has_exit() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    assert_eq!(room.exits.len(), 1);
    assert_eq!(room.exits[0].target_room, "street");
    assert_eq!(room.exits[0].transition, "fade");
}

#[test]
fn room_music_is_optional() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    assert!(room.music.is_none());
}

#[test]
fn room_with_music() {
    let ron = r#"(
        id: "bar",
        background_color: (0.0, 0.0, 0.0, 1.0),
        layers: [],
        walk_areas: [],
        walkbehinds: [],
        hotspots: [],
        exits: [],
        music: Some("bar_theme.ogg"),
    )"#;
    let room: RoomDef = ron::from_str(ron).unwrap();
    assert_eq!(room.music.as_deref(), Some("bar_theme.ogg"));
}

#[test]
fn room_serialize_round_trip() {
    let original: RoomDef = ron::from_str(SAMPLE_ROOM).expect("Failed to parse RON");
    let serialized = original.to_ron().expect("Failed to serialize");
    let deserialized: RoomDef = ron::from_str(&serialized).expect("Failed to re-parse RON");
    assert_eq!(original.id, deserialized.id);
    assert_eq!(original.layers.len(), deserialized.layers.len());
    assert_eq!(original.walk_areas.len(), deserialized.walk_areas.len());
    assert_eq!(original.hotspots.len(), deserialized.hotspots.len());
    assert_eq!(original.exits.len(), deserialized.exits.len());
    assert_eq!(original.music, deserialized.music);
    assert_eq!(original.hotspots[0].id, deserialized.hotspots[0].id);
    assert_eq!(original.exits[0].target_room, deserialized.exits[0].target_room);
}

#[test]
fn room_from_ron_bytes_round_trip() {
    let bytes = SAMPLE_ROOM.as_bytes();
    let room = RoomDef::from_ron_bytes(bytes).expect("Failed to parse RON bytes");
    assert_eq!(room.id, "tavern");
    assert_eq!(room.hotspots.len(), 1);
    assert_eq!(room.exits.len(), 1);
}

#[test]
fn room_from_ron_bytes_invalid_utf8() {
    let bad_bytes: &[u8] = &[0xFF, 0xFE, 0x00];
    let result = RoomDef::from_ron_bytes(bad_bytes);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("UTF-8"));
}
