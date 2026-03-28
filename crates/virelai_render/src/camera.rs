use virelai_core::Vector2;

/// 2D camera with orthographic projection (Y-down screen coordinates).
pub struct Camera2D {
    position: Vector2,
    viewport: Vector2,
    follow_speed: f32,
}

impl Camera2D {
    pub fn new(viewport_w: f32, viewport_h: f32) -> Self {
        Self {
            position: Vector2::ZERO,
            viewport: Vector2::new(viewport_w, viewport_h),
            follow_speed: 10.0,
        }
    }

    pub fn position(&self) -> Vector2 { self.position }
    pub fn set_position(&mut self, pos: Vector2) { self.position = pos; }
    pub fn viewport_size(&self) -> Vector2 { self.viewport }
    pub fn resize(&mut self, width: f32, height: f32) { self.viewport = Vector2::new(width, height); }
    pub fn set_follow_speed(&mut self, speed: f32) { self.follow_speed = speed; }

    /// Smoothly move the camera to center the target in the viewport.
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
