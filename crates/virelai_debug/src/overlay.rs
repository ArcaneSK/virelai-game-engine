use virelai_core::{Color, Rect, Vector2};
use virelai_render::bitmap_font::BitmapFont;
use virelai_render::renderer::Renderer;
use virelai_render::sprite::DrawCommand;

/// Holds toggle state for the debug overlay.
pub struct DebugOverlay {
    pub enabled: bool,
    pub show_hotspots: bool,
    pub show_walkgrid: bool,
    pub show_walkareas: bool,
    pub show_exits: bool,
    pub show_perf: bool,
    pub show_player_info: bool,
}

impl DebugOverlay {
    pub fn new() -> Self {
        Self {
            enabled: false,
            show_hotspots: true,
            show_walkgrid: true,
            show_walkareas: true,
            show_exits: true,
            show_perf: true,
            show_player_info: true,
        }
    }

    /// Toggle a specific overlay type by name. Returns true if recognized.
    pub fn toggle(&mut self, overlay_type: &str) -> bool {
        match overlay_type {
            "hotspots" => { self.show_hotspots = !self.show_hotspots; true }
            "walkgrid" => { self.show_walkgrid = !self.show_walkgrid; true }
            "walkareas" => { self.show_walkareas = !self.show_walkareas; true }
            "exits" => { self.show_exits = !self.show_exits; true }
            "perf" => { self.show_perf = !self.show_perf; true }
            "player" => { self.show_player_info = !self.show_player_info; true }
            _ => false,
        }
    }
}

impl Default for DebugOverlay {
    fn default() -> Self { Self::new() }
}

/// Indices into the renderer's texture array for debug overlay solid-color textures.
/// Each is a 1x1 RGBA texture created during initialization.
pub struct DebugColorTextures {
    pub green: usize,       // hotspot regions (semi-transparent green)
    pub yellow: usize,      // walk-to dots
    pub blue: usize,        // walkable cells (semi-transparent blue)
    pub red: usize,         // blocked cells (semi-transparent red)
    pub cyan: usize,        // walk area polygon lines
    pub orange: usize,      // exit zones (semi-transparent orange)
    pub dark_bg: usize,     // console/perf background (dark gray, high opacity)
}

impl DebugColorTextures {
    /// Create all debug color textures in the renderer. Call in resumed() after renderer init.
    pub fn new(renderer: &mut Renderer) -> Self {
        let mut make = |r: u8, g: u8, b: u8, a: u8| -> usize {
            let data = [r, g, b, a];
            renderer.create_texture_rgba(&data, 1, 1)
                .expect("Failed to create debug color texture")
        };
        Self {
            green:   make(0, 200, 0, 100),
            yellow:  make(255, 255, 0, 220),
            blue:    make(60, 100, 255, 120),
            red:     make(255, 50, 50, 120),
            cyan:    make(0, 255, 255, 200),
            orange:  make(255, 165, 0, 100),
            dark_bg: make(20, 20, 30, 220),
        }
    }
}

/// Draw a dotted line from `from` to `to` using small squares along the path.
/// `tex` is a 1x1 color texture index. `dot_size` is the size of each dot.
/// `spacing` is the distance between dot centers.
pub fn draw_dotted_line(
    renderer: &mut Renderer,
    from: Vector2,
    to: Vector2,
    tex: usize,
    dot_size: f32,
    spacing: f32,
    depth: f32,
) {
    let delta = to - from;
    let length = delta.length();
    if length < 0.001 { return; }
    let dir = delta * (1.0 / length);
    let mut t = 0.0;
    while t <= length {
        let pos = Vector2::new(
            from.x + dir.x * t - dot_size * 0.5,
            from.y + dir.y * t - dot_size * 0.5,
        );
        renderer.draw(DrawCommand {
            texture_index: tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: pos,
            size: Vector2::new(dot_size, dot_size),
            depth,
            scroll_factor: 1.0, // World-space, scrolls with camera
        });
        t += spacing;
    }
}
