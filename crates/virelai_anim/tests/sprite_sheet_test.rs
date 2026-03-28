use virelai_anim::sprite_sheet::{SpriteFrame, SpriteSheet};
use virelai_core::Rect;

#[test]
fn create_sprite_sheet_with_dimensions() {
    let sheet = SpriteSheet::new(256, 256);
    assert_eq!(sheet.texture_width(), 256);
    assert_eq!(sheet.texture_height(), 256);
    assert_eq!(sheet.frame_count(), 0);
}

#[test]
fn add_named_frame() {
    let mut sheet = SpriteSheet::new(256, 256);
    sheet.add_frame(SpriteFrame {
        name: "idle_0".to_string(),
        region: Rect::new(0.0, 0.0, 64.0, 64.0),
    });
    assert_eq!(sheet.frame_count(), 1);
}

#[test]
fn get_frame_by_index() {
    let mut sheet = SpriteSheet::new(256, 256);
    sheet.add_frame(SpriteFrame {
        name: "walk_0".to_string(),
        region: Rect::new(0.0, 0.0, 64.0, 64.0),
    });
    let frame = sheet.frame(0).unwrap();
    assert_eq!(frame.name, "walk_0");
    assert_eq!(frame.region, Rect::new(0.0, 0.0, 64.0, 64.0));
}

#[test]
fn get_frame_by_name() {
    let mut sheet = SpriteSheet::new(256, 256);
    sheet.add_frame(SpriteFrame {
        name: "walk_0".to_string(),
        region: Rect::new(0.0, 0.0, 64.0, 64.0),
    });
    sheet.add_frame(SpriteFrame {
        name: "walk_1".to_string(),
        region: Rect::new(64.0, 0.0, 64.0, 64.0),
    });
    let frame = sheet.frame_by_name("walk_1").unwrap();
    assert_eq!(frame.region, Rect::new(64.0, 0.0, 64.0, 64.0));
}

#[test]
fn frame_by_name_returns_none_for_missing() {
    let sheet = SpriteSheet::new(256, 256);
    assert!(sheet.frame_by_name("nope").is_none());
}

#[test]
fn frame_index_by_name() {
    let mut sheet = SpriteSheet::new(256, 256);
    sheet.add_frame(SpriteFrame {
        name: "a".to_string(),
        region: Rect::new(0.0, 0.0, 32.0, 32.0),
    });
    sheet.add_frame(SpriteFrame {
        name: "b".to_string(),
        region: Rect::new(32.0, 0.0, 32.0, 32.0),
    });
    assert_eq!(sheet.frame_index("a"), Some(0));
    assert_eq!(sheet.frame_index("b"), Some(1));
    assert_eq!(sheet.frame_index("c"), None);
}

#[test]
fn uv_coords_normalized_to_texture_size() {
    let mut sheet = SpriteSheet::new(256, 128);
    sheet.add_frame(SpriteFrame {
        name: "f".to_string(),
        region: Rect::new(64.0, 0.0, 64.0, 64.0),
    });
    let (u0, v0, u1, v1) = sheet.uv_coords(0).unwrap();
    assert!((u0 - 0.25).abs() < 0.001);
    assert!((v0 - 0.0).abs() < 0.001);
    assert!((u1 - 0.5).abs() < 0.001);
    assert!((v1 - 0.5).abs() < 0.001);
}

#[test]
fn from_grid_creates_uniform_frames() {
    let sheet = SpriteSheet::from_grid(256, 128, 64, 64);
    assert_eq!(sheet.frame_count(), 8);
    let f0 = sheet.frame(0).unwrap();
    assert_eq!(f0.region, Rect::new(0.0, 0.0, 64.0, 64.0));
    let f1 = sheet.frame(1).unwrap();
    assert_eq!(f1.region, Rect::new(64.0, 0.0, 64.0, 64.0));
    let f4 = sheet.frame(4).unwrap();
    assert_eq!(f4.region, Rect::new(0.0, 64.0, 64.0, 64.0));
}
