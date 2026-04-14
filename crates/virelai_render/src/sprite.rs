use virelai_core::{Rect, Vector2};
use crate::pipeline::Vertex;

/// A single draw command queued for rendering.
pub struct DrawCommand {
    pub texture_index: usize,
    pub src_rect: Rect,
    pub position: Vector2,
    pub size: Vector2,
    pub depth: f32,
    pub scroll_factor: f32,
}

impl DrawCommand {
    /// Build the 4 vertices for this quad.
    pub fn vertices(&self, tex_width: u32, tex_height: u32, camera_x: f32, camera_y: f32) -> [Vertex; 4] {
        let tw = tex_width as f32;
        let th = tex_height as f32;
        let u0 = self.src_rect.x / tw;
        let v0 = self.src_rect.y / th;
        let u1 = (self.src_rect.x + self.src_rect.width) / tw;
        let v1 = (self.src_rect.y + self.src_rect.height) / th;
        // Parallax offset: scroll_factor=1.0 means fully world-space (moves with camera),
        // scroll_factor=0.0 means fixed on screen (no camera movement).
        // We ADD camera*(1-sf) so that the view_projection's camera subtraction cancels out
        // for screen-space elements.
        let px = self.position.x + camera_x * (1.0 - self.scroll_factor);
        let py = self.position.y + camera_y * (1.0 - self.scroll_factor);
        [
            Vertex { position: [px, py], tex_coords: [u0, v0] },
            Vertex { position: [px + self.size.x, py], tex_coords: [u1, v0] },
            Vertex { position: [px, py + self.size.y], tex_coords: [u0, v1] },
            Vertex { position: [px + self.size.x, py + self.size.y], tex_coords: [u1, v1] },
        ]
    }
}
