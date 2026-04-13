//! Viewport rendering and camera control.

/// Convert screen position to world coordinates.
///
/// `screen_pos`: mouse position in screen pixels.
/// `viewport_offset`: position of the viewport image widget in screen space.
/// `zoom`: current zoom level.
/// `camera_offset`: camera position in world space.
pub fn screen_to_world(
    screen_pos: (f32, f32),
    viewport_offset: (f32, f32),
    zoom: f32,
    camera_offset: (f32, f32),
) -> (f32, f32) {
    let vx = screen_pos.0 - viewport_offset.0;
    let vy = screen_pos.1 - viewport_offset.1;
    (vx / zoom + camera_offset.0, vy / zoom + camera_offset.1)
}

/// Convert world coordinates to screen position.
///
/// Inverse of `screen_to_world`.
pub fn world_to_screen(
    world_pos: (f32, f32),
    viewport_offset: (f32, f32),
    zoom: f32,
    camera_offset: (f32, f32),
) -> (f32, f32) {
    let vx = (world_pos.0 - camera_offset.0) * zoom;
    let vy = (world_pos.1 - camera_offset.1) * zoom;
    (vx + viewport_offset.0, vy + viewport_offset.1)
}
