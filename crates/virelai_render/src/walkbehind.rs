use virelai_core::Rect;

pub struct WalkbehindRegion {
    pub bounds: Rect,
    baseline_y: f32,
}

impl WalkbehindRegion {
    pub fn new(bounds: Rect, baseline_y: f32) -> Self {
        Self { bounds, baseline_y }
    }

    pub fn depth(&self) -> f32 { self.baseline_y }

    pub fn is_sprite_in_front(&self, sprite_foot_y: f32) -> bool {
        sprite_foot_y >= self.baseline_y
    }
}
