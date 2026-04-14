use virelai_core::Vector2;

/// 2D camera with orthographic projection (Y-down screen coordinates).
///
/// Supports room bounds clamping: when bounds are set, the camera never
/// shows areas outside the room. If the room is smaller than the viewport,
/// the room is centered on screen.
pub struct Camera2D {
    position: Vector2,
    viewport: Vector2,
    follow_speed: f32,
    /// Room bounds (width, height). When set, camera is clamped to these bounds.
    /// None = unclamped (legacy behavior).
    room_bounds: Option<(f32, f32)>,
}

impl Camera2D {
    pub fn new(viewport_w: f32, viewport_h: f32) -> Self {
        Self {
            position: Vector2::ZERO,
            viewport: Vector2::new(viewport_w, viewport_h),
            follow_speed: 10.0,
            room_bounds: None,
        }
    }

    pub fn position(&self) -> Vector2 { self.position }
    pub fn set_position(&mut self, pos: Vector2) { self.position = pos; }
    pub fn viewport_size(&self) -> Vector2 { self.viewport }
    pub fn resize(&mut self, width: f32, height: f32) { self.viewport = Vector2::new(width, height); }
    pub fn set_follow_speed(&mut self, speed: f32) { self.follow_speed = speed; }

    /// Set the room bounds for camera clamping. Call this when entering a new room.
    /// The camera will never show areas outside (0,0)-(width,height).
    pub fn set_room_bounds(&mut self, width: f32, height: f32) {
        self.room_bounds = Some((width, height));
    }

    /// Clear room bounds (unclamped camera).
    pub fn clear_room_bounds(&mut self) {
        self.room_bounds = None;
    }

    /// Smoothly move the camera to center the target in the viewport,
    /// then clamp to room bounds so the scene edges are never visible.
    pub fn follow(&mut self, target: Vector2, dt: f32) {
        let desired = Vector2::new(
            target.x - self.viewport.x / 2.0,
            target.y - self.viewport.y / 2.0,
        );
        let t = 1.0 - (-self.follow_speed * dt).exp();
        self.position = Vector2::new(
            self.position.x + (desired.x - self.position.x) * t,
            self.position.y + (desired.y - self.position.y) * t,
        );

        // Clamp to room bounds (adventure game style camera)
        if let Some((room_w, room_h)) = self.room_bounds {
            if room_w <= self.viewport.x {
                // Room is narrower than viewport — center it
                self.position.x = (room_w - self.viewport.x) / 2.0;
            } else {
                // Clamp so camera never shows beyond room edges
                self.position.x = self.position.x.clamp(0.0, room_w - self.viewport.x);
            }

            if room_h <= self.viewport.y {
                // Room is shorter than viewport — center it
                self.position.y = (room_h - self.viewport.y) / 2.0;
            } else {
                self.position.y = self.position.y.clamp(0.0, room_h - self.viewport.y);
            }
        }
    }

    /// Column-major 4x4 orthographic view-projection matrix.
    /// Maps world coords to clip space with Y-down convention:
    /// (cam.x, cam.y) → (-1, +1), (cam.x+w, cam.y+h) → (+1, -1)
    pub fn view_projection(&self) -> [f32; 16] {
        let l = self.position.x;
        let r = self.position.x + self.viewport.x;
        let t = self.position.y;
        let b = self.position.y + self.viewport.y;
        let sx = 2.0 / (r - l);
        let sy = 2.0 / (t - b);
        let tx = -(r + l) / (r - l);
        let ty = -(t + b) / (t - b);
        [
            sx,  0.0, 0.0, 0.0,
            0.0, sy,  0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            tx,  ty,  0.0, 1.0,
        ]
    }
}
