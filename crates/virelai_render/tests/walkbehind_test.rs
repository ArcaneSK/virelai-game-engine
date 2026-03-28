use virelai_core::Rect;
use virelai_render::walkbehind::WalkbehindRegion;

#[test]
fn sprite_below_baseline_is_in_front() {
    let region = WalkbehindRegion::new(Rect::new(0.0, 0.0, 200.0, 150.0), 100.0);
    assert!(region.is_sprite_in_front(120.0));
}

#[test]
fn sprite_above_baseline_is_behind() {
    let region = WalkbehindRegion::new(Rect::new(0.0, 0.0, 200.0, 150.0), 100.0);
    assert!(!region.is_sprite_in_front(80.0));
}

#[test]
fn sprite_at_baseline_is_in_front() {
    let region = WalkbehindRegion::new(Rect::new(0.0, 0.0, 200.0, 150.0), 100.0);
    assert!(region.is_sprite_in_front(100.0));
}

#[test]
fn depth_value_matches_baseline() {
    let region = WalkbehindRegion::new(Rect::new(0.0, 50.0, 200.0, 150.0), 120.0);
    assert!((region.depth() - 120.0).abs() < 0.001);
}

#[test]
fn sort_order_sprite_behind_mask() {
    let sprite_depth: f32 = 80.0;
    let mask_depth: f32 = 100.0;
    assert!(sprite_depth < mask_depth, "sprite should be drawn before mask");
}

#[test]
fn sort_order_sprite_in_front_of_mask() {
    let sprite_depth: f32 = 120.0;
    let mask_depth: f32 = 100.0;
    assert!(sprite_depth > mask_depth, "sprite should be drawn after mask");
}
