use virelai_core::Vector2;
use virelai_render::camera::Camera2D;

#[test]
fn default_camera_at_origin() {
    let cam = Camera2D::new(1280.0, 720.0);
    assert_eq!(cam.position(), Vector2::ZERO);
    assert_eq!(cam.viewport_size(), Vector2::new(1280.0, 720.0));
}

#[test]
fn set_position() {
    let mut cam = Camera2D::new(1280.0, 720.0);
    cam.set_position(Vector2::new(100.0, 200.0));
    assert_eq!(cam.position(), Vector2::new(100.0, 200.0));
}

#[test]
fn follow_snaps_when_speed_is_very_high() {
    let mut cam = Camera2D::new(1280.0, 720.0);
    cam.set_follow_speed(1000.0);
    cam.follow(Vector2::new(500.0, 300.0), 1.0);
    let expected_x = 500.0 - 640.0;
    let expected_y = 300.0 - 360.0;
    let pos = cam.position();
    assert!((pos.x - expected_x).abs() < 1.0, "x: got {} expected {}", pos.x, expected_x);
    assert!((pos.y - expected_y).abs() < 1.0, "y: got {} expected {}", pos.y, expected_y);
}

#[test]
fn follow_moves_toward_target_smoothly() {
    let mut cam = Camera2D::new(1280.0, 720.0);
    cam.set_follow_speed(5.0);
    cam.follow(Vector2::new(1000.0, 500.0), 0.016);
    let pos = cam.position();
    let target_x = 1000.0 - 640.0;
    assert!(pos.x > 0.0, "should have moved right");
    assert!(pos.x < target_x, "should not have reached target yet");
}

#[test]
fn resize_updates_viewport() {
    let mut cam = Camera2D::new(1280.0, 720.0);
    cam.resize(1920.0, 1080.0);
    assert_eq!(cam.viewport_size(), Vector2::new(1920.0, 1080.0));
}

#[test]
fn view_projection_is_4x4_matrix() {
    let cam = Camera2D::new(1280.0, 720.0);
    let vp = cam.view_projection();
    assert_eq!(vp.len(), 16);
}

#[test]
fn view_projection_maps_top_left_to_ndc() {
    let cam = Camera2D::new(1280.0, 720.0);
    let vp = cam.view_projection();
    let (clip_x, clip_y) = transform_point(&vp, 0.0, 0.0);
    assert!((clip_x - (-1.0)).abs() < 0.001, "clip_x: {clip_x}");
    assert!((clip_y - 1.0).abs() < 0.001, "clip_y: {clip_y}");
}

#[test]
fn view_projection_maps_bottom_right_to_ndc() {
    let cam = Camera2D::new(1280.0, 720.0);
    let vp = cam.view_projection();
    let (clip_x, clip_y) = transform_point(&vp, 1280.0, 720.0);
    assert!((clip_x - 1.0).abs() < 0.001, "clip_x: {clip_x}");
    assert!((clip_y - (-1.0)).abs() < 0.001, "clip_y: {clip_y}");
}

#[test]
fn view_projection_accounts_for_camera_offset() {
    let mut cam = Camera2D::new(1280.0, 720.0);
    cam.set_position(Vector2::new(100.0, 50.0));
    let vp = cam.view_projection();
    let (clip_x, clip_y) = transform_point(&vp, 100.0, 50.0);
    assert!((clip_x - (-1.0)).abs() < 0.001, "clip_x: {clip_x}");
    assert!((clip_y - 1.0).abs() < 0.001, "clip_y: {clip_y}");
}

fn transform_point(vp: &[f32; 16], x: f32, y: f32) -> (f32, f32) {
    let clip_x = vp[0] * x + vp[4] * y + vp[12];
    let clip_y = vp[1] * x + vp[5] * y + vp[13];
    (clip_x, clip_y)
}
