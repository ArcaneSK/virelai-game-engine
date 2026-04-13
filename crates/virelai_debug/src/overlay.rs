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

// ---------------------------------------------------------------------------
// Overlay render functions
// ---------------------------------------------------------------------------

/// Draw semi-transparent green rects over hotspot regions, ID text labels,
/// and yellow dots at walk-to positions.
pub fn draw_hotspot_overlay(
    renderer: &mut Renderer,
    font: &BitmapFont,
    hotspots: &[(Rect, String, Option<Vector2>)],
    hotspot_tex: usize,
    walk_to_tex: usize,
    depth: f32,
) {
    for (region, id, walk_to) in hotspots {
        // Green semi-transparent rect
        renderer.draw(DrawCommand {
            texture_index: hotspot_tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: Vector2::new(region.x, region.y),
            size: Vector2::new(region.width, region.height),
            depth,
            scroll_factor: 1.0,
        });
        // ID label (world-space, scrolls with camera)
        font.draw_text(
            renderer, id,
            Vector2::new(region.x + 2.0, region.y + 2.0),
            Color::WHITE, 1.0, depth + 1.0, 1.0,
        );
        // Walk-to dot
        if let Some(wt) = walk_to {
            renderer.draw(DrawCommand {
                texture_index: walk_to_tex,
                src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
                position: Vector2::new(wt.x - 3.0, wt.y - 3.0),
                size: Vector2::new(6.0, 6.0),
                depth: depth + 0.5,
                scroll_factor: 1.0,
            });
        }
    }
}

/// Draw blue dots for walkable cells and red dots for blocked cells.
#[allow(clippy::too_many_arguments)]
pub fn draw_walkgrid_overlay(
    renderer: &mut Renderer,
    grid_width: usize,
    grid_height: usize,
    cell_size: f32,
    origin: Vector2,
    walkable: &[bool],
    walkable_tex: usize,
    blocked_tex: usize,
    depth: f32,
) {
    // Skip cells if grid is large to limit draw calls
    let skip = if grid_width * grid_height > 5000 { 2 } else { 1 };
    let dot_size = 3.0;
    for gy in (0..grid_height).step_by(skip) {
        for gx in (0..grid_width).step_by(skip) {
            let is_walkable = walkable.get(gy * grid_width + gx).copied().unwrap_or(false);
            let tex = if is_walkable { walkable_tex } else { blocked_tex };
            let cx = origin.x + (gx as f32 + 0.5) * cell_size;
            let cy = origin.y + (gy as f32 + 0.5) * cell_size;
            renderer.draw(DrawCommand {
                texture_index: tex,
                src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
                position: Vector2::new(cx - dot_size * 0.5, cy - dot_size * 0.5),
                size: Vector2::new(dot_size, dot_size),
                depth,
                scroll_factor: 1.0,
            });
        }
    }
}

/// Draw cyan dotted polygon edges for walk areas with area ID labels.
pub fn draw_walkarea_overlay(
    renderer: &mut Renderer,
    font: &BitmapFont,
    walk_areas: &[(String, Vec<(f32, f32)>)],
    line_tex: usize,
    depth: f32,
) {
    for (id, polygon) in walk_areas {
        if polygon.len() < 2 { continue; }
        // Draw edges
        for i in 0..polygon.len() {
            let (ax, ay) = polygon[i];
            let (bx, by) = polygon[(i + 1) % polygon.len()];
            draw_dotted_line(
                renderer,
                Vector2::new(ax, ay),
                Vector2::new(bx, by),
                line_tex, 2.0, 4.0, depth,
            );
        }
        // Label at first vertex (world-space, scrolls with camera)
        if let Some(&(px, py)) = polygon.first() {
            font.draw_text(
                renderer, id,
                Vector2::new(px + 4.0, py - 12.0),
                Color::WHITE, 1.0, depth + 1.0, 1.0,
            );
        }
    }
}

/// Draw orange semi-transparent rects over exit zones with target room labels.
pub fn draw_exit_overlay(
    renderer: &mut Renderer,
    font: &BitmapFont,
    exits: &[(Rect, String)],
    exit_tex: usize,
    depth: f32,
) {
    for (region, target_room) in exits {
        renderer.draw(DrawCommand {
            texture_index: exit_tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: Vector2::new(region.x, region.y),
            size: Vector2::new(region.width, region.height),
            depth,
            scroll_factor: 1.0,
        });
        // Exit label (world-space, scrolls with camera)
        font.draw_text(
            renderer,
            &format!("-> {}", target_room),
            Vector2::new(region.x + 2.0, region.y + 2.0),
            Color::WHITE, 1.0, depth + 1.0, 1.0,
        );
    }
}

/// Draw player position text near the player (world-space).
pub fn draw_player_info(
    renderer: &mut Renderer,
    font: &BitmapFont,
    player_pos: Vector2,
    depth: f32,
) {
    let text = format!("({:.0}, {:.0})", player_pos.x, player_pos.y);
    // World-space, scrolls with camera
    font.draw_text(
        renderer, &text,
        Vector2::new(player_pos.x - 20.0, player_pos.y - 16.0),
        Color::WHITE, 1.0, depth, 1.0,
    );
}

/// Draw FPS/frame/draws/textures text in top-right with dark background (screen-space).
pub fn draw_perf_stats(
    renderer: &mut Renderer,
    font: &BitmapFont,
    stats: &crate::perf::PerfStats,
    bg_tex: usize,
    screen_width: f32,
    depth: f32,
) {
    let line1 = format!("FPS: {:.1}  Frame: {:.1}ms", stats.fps, stats.frame_time_ms);
    let line2 = format!("Draws: {}  Textures: {}", stats.draw_calls, stats.texture_count);
    let text = format!("{}\n{}", line1, line2);

    let scale = 1.5;
    let (tw, th) = font.measure_text(&text, scale);
    let padding = 6.0;
    let x = screen_width - tw - padding * 2.0 - 10.0;
    let y = 10.0;

    // Background rect
    renderer.draw(DrawCommand {
        texture_index: bg_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(x, y),
        size: Vector2::new(tw + padding * 2.0, th + padding * 2.0),
        depth,
        scroll_factor: 0.0,
    });

    // Text (screen-space, does not scroll)
    font.draw_text(
        renderer, &text,
        Vector2::new(x + padding, y + padding),
        Color::WHITE, scale, depth + 1.0, 0.0,
    );
}
