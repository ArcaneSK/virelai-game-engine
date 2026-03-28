use std::collections::HashMap;
use virelai_core::Rect;

#[derive(Debug, Clone)]
pub struct SpriteFrame {
    pub name: String,
    pub region: Rect,
}

pub struct SpriteSheet {
    texture_width: u32,
    texture_height: u32,
    frames: Vec<SpriteFrame>,
    name_to_index: HashMap<String, usize>,
}

impl SpriteSheet {
    pub fn new(texture_width: u32, texture_height: u32) -> Self {
        Self { texture_width, texture_height, frames: Vec::new(), name_to_index: HashMap::new() }
    }

    pub fn from_grid(texture_width: u32, texture_height: u32, cell_w: u32, cell_h: u32) -> Self {
        let cols = texture_width / cell_w;
        let rows = texture_height / cell_h;
        let mut sheet = Self::new(texture_width, texture_height);
        for row in 0..rows {
            for col in 0..cols {
                let idx = row * cols + col;
                sheet.add_frame(SpriteFrame {
                    name: format!("frame_{idx}"),
                    region: Rect::new((col * cell_w) as f32, (row * cell_h) as f32, cell_w as f32, cell_h as f32),
                });
            }
        }
        sheet
    }

    pub fn texture_width(&self) -> u32 { self.texture_width }
    pub fn texture_height(&self) -> u32 { self.texture_height }
    pub fn frame_count(&self) -> usize { self.frames.len() }

    pub fn add_frame(&mut self, frame: SpriteFrame) {
        let idx = self.frames.len();
        self.name_to_index.insert(frame.name.clone(), idx);
        self.frames.push(frame);
    }

    pub fn frame(&self, index: usize) -> Option<&SpriteFrame> { self.frames.get(index) }

    pub fn frame_by_name(&self, name: &str) -> Option<&SpriteFrame> {
        self.name_to_index.get(name).and_then(|&i| self.frames.get(i))
    }

    pub fn frame_index(&self, name: &str) -> Option<usize> { self.name_to_index.get(name).copied() }

    pub fn uv_coords(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let frame = self.frames.get(index)?;
        let tw = self.texture_width as f32;
        let th = self.texture_height as f32;
        Some((
            frame.region.x / tw,
            frame.region.y / th,
            (frame.region.x + frame.region.width) / tw,
            (frame.region.y + frame.region.height) / th,
        ))
    }
}
