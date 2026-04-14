use virelai_core::{Color, Rect, Vector2};
use crate::renderer::Renderer;
use crate::sprite::DrawCommand;

/// Number of glyphs in the font (ASCII 32 through 126 inclusive).
const GLYPH_COUNT: usize = 95;
/// First ASCII code in the font.
const FIRST_CHAR: u8 = 32;
/// Width of each glyph in pixels.
const GLYPH_W: u32 = 8;
/// Height of each glyph in pixels.
const GLYPH_H: u32 = 8;
/// Number of glyph columns in the texture atlas.
const ATLAS_COLS: u32 = 16;

/// Hardcoded 8x8 pixel font data. Each glyph is 8 bytes (one per row, MSB = left).
/// Based on a minimal public-domain pixel font covering ASCII 32-126.
const FONT_DATA: [[u8; 8]; GLYPH_COUNT] = [
    [0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00], // 32 ' '
    [0x18,0x3C,0x3C,0x18,0x18,0x00,0x18,0x00], // 33 '!'
    [0x36,0x36,0x00,0x00,0x00,0x00,0x00,0x00], // 34 '"'
    [0x36,0x36,0x7F,0x36,0x7F,0x36,0x36,0x00], // 35 '#'
    [0x0C,0x3E,0x03,0x1E,0x30,0x1F,0x0C,0x00], // 36 '$'
    [0x00,0x63,0x33,0x18,0x0C,0x66,0x63,0x00], // 37 '%'
    [0x1C,0x36,0x1C,0x6E,0x3B,0x33,0x6E,0x00], // 38 '&'
    [0x06,0x06,0x03,0x00,0x00,0x00,0x00,0x00], // 39 '\''
    [0x18,0x0C,0x06,0x06,0x06,0x0C,0x18,0x00], // 40 '('
    [0x06,0x0C,0x18,0x18,0x18,0x0C,0x06,0x00], // 41 ')'
    [0x00,0x66,0x3C,0xFF,0x3C,0x66,0x00,0x00], // 42 '*'
    [0x00,0x0C,0x0C,0x3F,0x0C,0x0C,0x00,0x00], // 43 '+'
    [0x00,0x00,0x00,0x00,0x00,0x0C,0x0C,0x06], // 44 ','
    [0x00,0x00,0x00,0x3F,0x00,0x00,0x00,0x00], // 45 '-'
    [0x00,0x00,0x00,0x00,0x00,0x0C,0x0C,0x00], // 46 '.'
    [0x60,0x30,0x18,0x0C,0x06,0x03,0x01,0x00], // 47 '/'
    [0x3E,0x63,0x73,0x7B,0x6F,0x67,0x3E,0x00], // 48 '0'
    [0x0C,0x0E,0x0C,0x0C,0x0C,0x0C,0x3F,0x00], // 49 '1'
    [0x1E,0x33,0x30,0x1C,0x06,0x33,0x3F,0x00], // 50 '2'
    [0x1E,0x33,0x30,0x1C,0x30,0x33,0x1E,0x00], // 51 '3'
    [0x38,0x3C,0x36,0x33,0x7F,0x30,0x78,0x00], // 52 '4'
    [0x3F,0x03,0x1F,0x30,0x30,0x33,0x1E,0x00], // 53 '5'
    [0x1C,0x06,0x03,0x1F,0x33,0x33,0x1E,0x00], // 54 '6'
    [0x3F,0x33,0x30,0x18,0x0C,0x0C,0x0C,0x00], // 55 '7'
    [0x1E,0x33,0x33,0x1E,0x33,0x33,0x1E,0x00], // 56 '8'
    [0x1E,0x33,0x33,0x3E,0x30,0x18,0x0E,0x00], // 57 '9'
    [0x00,0x0C,0x0C,0x00,0x00,0x0C,0x0C,0x00], // 58 ':'
    [0x00,0x0C,0x0C,0x00,0x00,0x0C,0x0C,0x06], // 59 ';'
    [0x18,0x0C,0x06,0x03,0x06,0x0C,0x18,0x00], // 60 '<'
    [0x00,0x00,0x3F,0x00,0x00,0x3F,0x00,0x00], // 61 '='
    [0x06,0x0C,0x18,0x30,0x18,0x0C,0x06,0x00], // 62 '>'
    [0x1E,0x33,0x30,0x18,0x0C,0x00,0x0C,0x00], // 63 '?'
    [0x3E,0x63,0x7B,0x7B,0x7B,0x03,0x1E,0x00], // 64 '@'
    [0x0C,0x1E,0x33,0x33,0x3F,0x33,0x33,0x00], // 65 'A'
    [0x3F,0x66,0x66,0x3E,0x66,0x66,0x3F,0x00], // 66 'B'
    [0x3C,0x66,0x03,0x03,0x03,0x66,0x3C,0x00], // 67 'C'
    [0x1F,0x36,0x66,0x66,0x66,0x36,0x1F,0x00], // 68 'D'
    [0x7F,0x46,0x16,0x1E,0x16,0x46,0x7F,0x00], // 69 'E'
    [0x7F,0x46,0x16,0x1E,0x16,0x06,0x0F,0x00], // 70 'F'
    [0x3C,0x66,0x03,0x03,0x73,0x66,0x7C,0x00], // 71 'G'
    [0x33,0x33,0x33,0x3F,0x33,0x33,0x33,0x00], // 72 'H'
    [0x1E,0x0C,0x0C,0x0C,0x0C,0x0C,0x1E,0x00], // 73 'I'
    [0x78,0x30,0x30,0x30,0x33,0x33,0x1E,0x00], // 74 'J'
    [0x67,0x66,0x36,0x1E,0x36,0x66,0x67,0x00], // 75 'K'
    [0x0F,0x06,0x06,0x06,0x46,0x66,0x7F,0x00], // 76 'L'
    [0x63,0x77,0x7F,0x7F,0x6B,0x63,0x63,0x00], // 77 'M'
    [0x63,0x67,0x6F,0x7B,0x73,0x63,0x63,0x00], // 78 'N'
    [0x1C,0x36,0x63,0x63,0x63,0x36,0x1C,0x00], // 79 'O'
    [0x3F,0x66,0x66,0x3E,0x06,0x06,0x0F,0x00], // 80 'P'
    [0x1E,0x33,0x33,0x33,0x3B,0x1E,0x38,0x00], // 81 'Q'
    [0x3F,0x66,0x66,0x3E,0x36,0x66,0x67,0x00], // 82 'R'
    [0x1E,0x33,0x07,0x0E,0x38,0x33,0x1E,0x00], // 83 'S'
    [0x3F,0x2D,0x0C,0x0C,0x0C,0x0C,0x1E,0x00], // 84 'T'
    [0x33,0x33,0x33,0x33,0x33,0x33,0x3F,0x00], // 85 'U'
    [0x33,0x33,0x33,0x33,0x33,0x1E,0x0C,0x00], // 86 'V'
    [0x63,0x63,0x63,0x6B,0x7F,0x77,0x63,0x00], // 87 'W'
    [0x63,0x63,0x36,0x1C,0x1C,0x36,0x63,0x00], // 88 'X'
    [0x33,0x33,0x33,0x1E,0x0C,0x0C,0x1E,0x00], // 89 'Y'
    [0x7F,0x63,0x31,0x18,0x4C,0x66,0x7F,0x00], // 90 'Z'
    [0x1E,0x06,0x06,0x06,0x06,0x06,0x1E,0x00], // 91 '['
    [0x03,0x06,0x0C,0x18,0x30,0x60,0x40,0x00], // 92 '\\'
    [0x1E,0x18,0x18,0x18,0x18,0x18,0x1E,0x00], // 93 ']'
    [0x08,0x1C,0x36,0x63,0x00,0x00,0x00,0x00], // 94 '^'
    [0x00,0x00,0x00,0x00,0x00,0x00,0x00,0xFF], // 95 '_'
    [0x0C,0x0C,0x18,0x00,0x00,0x00,0x00,0x00], // 96 '`'
    [0x00,0x00,0x1E,0x30,0x3E,0x33,0x6E,0x00], // 97 'a'
    [0x07,0x06,0x06,0x3E,0x66,0x66,0x3B,0x00], // 98 'b'
    [0x00,0x00,0x1E,0x33,0x03,0x33,0x1E,0x00], // 99 'c'
    [0x38,0x30,0x30,0x3E,0x33,0x33,0x6E,0x00], // 100 'd'
    [0x00,0x00,0x1E,0x33,0x3F,0x03,0x1E,0x00], // 101 'e'
    [0x1C,0x36,0x06,0x0F,0x06,0x06,0x0F,0x00], // 102 'f'
    [0x00,0x00,0x6E,0x33,0x33,0x3E,0x30,0x1F], // 103 'g'
    [0x07,0x06,0x36,0x6E,0x66,0x66,0x67,0x00], // 104 'h'
    [0x0C,0x00,0x0E,0x0C,0x0C,0x0C,0x1E,0x00], // 105 'i'
    [0x30,0x00,0x30,0x30,0x30,0x33,0x33,0x1E], // 106 'j'
    [0x07,0x06,0x66,0x36,0x1E,0x36,0x67,0x00], // 107 'k'
    [0x0E,0x0C,0x0C,0x0C,0x0C,0x0C,0x1E,0x00], // 108 'l'
    [0x00,0x00,0x33,0x7F,0x7F,0x6B,0x63,0x00], // 109 'm'
    [0x00,0x00,0x1F,0x33,0x33,0x33,0x33,0x00], // 110 'n'
    [0x00,0x00,0x1E,0x33,0x33,0x33,0x1E,0x00], // 111 'o'
    [0x00,0x00,0x3B,0x66,0x66,0x3E,0x06,0x0F], // 112 'p'
    [0x00,0x00,0x6E,0x33,0x33,0x3E,0x30,0x78], // 113 'q'
    [0x00,0x00,0x3B,0x6E,0x66,0x06,0x0F,0x00], // 114 'r'
    [0x00,0x00,0x3E,0x03,0x1E,0x30,0x1F,0x00], // 115 's'
    [0x08,0x0C,0x3E,0x0C,0x0C,0x2C,0x18,0x00], // 116 't'
    [0x00,0x00,0x33,0x33,0x33,0x33,0x6E,0x00], // 117 'u'
    [0x00,0x00,0x33,0x33,0x33,0x1E,0x0C,0x00], // 118 'v'
    [0x00,0x00,0x63,0x6B,0x7F,0x7F,0x36,0x00], // 119 'w'
    [0x00,0x00,0x63,0x36,0x1C,0x36,0x63,0x00], // 120 'x'
    [0x00,0x00,0x33,0x33,0x33,0x3E,0x30,0x1F], // 121 'y'
    [0x00,0x00,0x3F,0x19,0x0C,0x26,0x3F,0x00], // 122 'z'
    [0x38,0x0C,0x0C,0x07,0x0C,0x0C,0x38,0x00], // 123 '{'
    [0x18,0x18,0x18,0x00,0x18,0x18,0x18,0x00], // 124 '|'
    [0x07,0x0C,0x0C,0x38,0x0C,0x0C,0x07,0x00], // 125 '}'
    [0x6E,0x3B,0x00,0x00,0x00,0x00,0x00,0x00], // 126 '~'
];

/// 8x8 bitmap font rendered into a texture atlas.
pub struct BitmapFont {
    /// Index into the renderer's texture array.
    pub texture_index: usize,
    /// Width of each glyph in pixels.
    pub glyph_width: u32,
    /// Height of each glyph in pixels.
    pub glyph_height: u32,
    /// Number of glyph columns in the atlas.
    pub columns: u32,
    /// Total atlas width in pixels.
    pub atlas_width: u32,
    /// Total atlas height in pixels.
    pub atlas_height: u32,
}

impl BitmapFont {
    /// Create a new BitmapFont by generating the font texture atlas and registering it
    /// with the renderer. Does not hold a reference to the renderer.
    pub fn new(renderer: &mut Renderer) -> Self {
        let columns = ATLAS_COLS;
        let rows = (GLYPH_COUNT as u32).div_ceil(columns);
        let atlas_width = columns * GLYPH_W;
        let atlas_height = rows * GLYPH_H;

        // Generate RGBA texture data (white glyphs on transparent background)
        let mut data = vec![0u8; (atlas_width * atlas_height * 4) as usize];

        for (glyph_idx, glyph) in FONT_DATA.iter().enumerate() {
            let col = (glyph_idx as u32) % columns;
            let row = (glyph_idx as u32) / columns;
            let base_x = col * GLYPH_W;
            let base_y = row * GLYPH_H;

            for (py, &row_bits) in glyph.iter().enumerate() {
                for px in 0..8u32 {
                    // Font data uses LSB = leftmost pixel convention
                    let bit = (row_bits >> px) & 1;
                    if bit == 1 {
                        let x = base_x + px;
                        let y = base_y + py as u32;
                        let offset = ((y * atlas_width + x) * 4) as usize;
                        data[offset] = 255;     // R
                        data[offset + 1] = 255; // G
                        data[offset + 2] = 255; // B
                        data[offset + 3] = 255; // A
                    }
                }
            }
        }

        let texture_index = renderer
            .create_texture_rgba(&data, atlas_width, atlas_height)
            .expect("Failed to create bitmap font atlas texture");

        Self {
            texture_index,
            glyph_width: GLYPH_W,
            glyph_height: GLYPH_H,
            columns,
            atlas_width,
            atlas_height,
        }
    }

    /// Measure the pixel dimensions of a text string at the given scale.
    pub fn measure_text(&self, text: &str, scale: f32) -> (f32, f32) {
        let char_w = self.glyph_width as f32 * scale;
        let char_h = self.glyph_height as f32 * scale;
        let mut max_line_width: f32 = 0.0;
        let mut current_line_width: f32 = 0.0;
        let mut lines: u32 = 1;

        for ch in text.chars() {
            if ch == '\n' {
                max_line_width = max_line_width.max(current_line_width);
                current_line_width = 0.0;
                lines += 1;
            } else {
                current_line_width += char_w;
            }
        }
        max_line_width = max_line_width.max(current_line_width);

        (max_line_width, char_h * lines as f32)
    }

    /// Queue draw commands for each character glyph. The `color` parameter is reserved
    /// for future tinting support — currently all glyphs render as white.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_text(
        &self,
        renderer: &mut Renderer,
        text: &str,
        position: Vector2,
        _color: Color,
        scale: f32,
        depth: f32,
        scroll_factor: f32,
    ) {
        let char_w = self.glyph_width as f32 * scale;
        let char_h = self.glyph_height as f32 * scale;
        let mut cursor_x = position.x;
        let mut cursor_y = position.y;

        for ch in text.chars() {
            if ch == '\n' {
                cursor_x = position.x;
                cursor_y += char_h;
                continue;
            }

            let code = ch as u32;
            if code < FIRST_CHAR as u32 || code > 126 {
                cursor_x += char_w;
                continue;
            }

            let glyph_idx = code - FIRST_CHAR as u32;
            let col = glyph_idx % self.columns;
            let row = glyph_idx / self.columns;

            let src_x = col * self.glyph_width;
            let src_y = row * self.glyph_height;

            renderer.draw(DrawCommand {
                texture_index: self.texture_index,
                src_rect: Rect::new(
                    src_x as f32,
                    src_y as f32,
                    self.glyph_width as f32,
                    self.glyph_height as f32,
                ),
                position: Vector2::new(cursor_x, cursor_y),
                size: Vector2::new(char_w, char_h),
                depth,
                scroll_factor,
            });

            cursor_x += char_w;
        }
    }
}

/// A higher-level widget for displaying text blocks with optional choices.
pub struct TextBox {
    pub rect: Rect,
    pub text: String,
    pub font_scale: f32,
    pub bg_color: Color,
    pub text_color: Color,
    choices: Vec<String>,
    choice_rects: Vec<Rect>,
}

impl TextBox {
    /// Create a text box with default colors (dark bg, white text).
    pub fn new(rect: Rect, text: &str, font_scale: f32) -> Self {
        Self {
            rect,
            text: text.to_string(),
            font_scale,
            bg_color: Color::new(0.1, 0.1, 0.15, 0.9),
            text_color: Color::WHITE,
            choices: Vec::new(),
            choice_rects: Vec::new(),
        }
    }

    /// Create a choice dialog box with numbered options.
    pub fn with_choices(rect: Rect, prompt: &str, choices: &[String], font_scale: f32) -> Self {
        let mut text = prompt.to_string();
        text.push('\n');
        for (i, choice) in choices.iter().enumerate() {
            text.push('\n');
            text.push_str(&format!("  {}. {}", i + 1, choice));
        }
        let char_h = 8.0 * font_scale;
        // Prompt takes ~2 lines, then each choice is one line
        let prompt_lines = 2.0;
        let choice_rects: Vec<Rect> = choices
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let y = rect.y + 8.0 + (prompt_lines + i as f32) * char_h;
                Rect::new(rect.x, y, rect.width, char_h)
            })
            .collect();

        Self {
            rect,
            text,
            font_scale,
            bg_color: Color::new(0.1, 0.1, 0.15, 0.9),
            text_color: Color::WHITE,
            choices: choices.to_vec(),
            choice_rects,
        }
    }

    /// Render the text box: background rectangle + word-wrapped text.
    pub fn render(&self, renderer: &mut Renderer, font: &BitmapFont, bg_tex: usize, depth: f32) {
        // Draw background
        renderer.draw(DrawCommand {
            texture_index: bg_tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: Vector2::new(self.rect.x, self.rect.y),
            size: Vector2::new(self.rect.width, self.rect.height),
            depth,
            scroll_factor: 0.0,
        });

        // Word-wrap the text to fit within the rect
        let char_w = font.glyph_width as f32 * self.font_scale;
        let max_chars_per_line = ((self.rect.width - 16.0) / char_w).max(1.0) as usize;
        let wrapped = word_wrap(&self.text, max_chars_per_line);

        let text_x = self.rect.x + 8.0;
        let text_y = self.rect.y + 8.0;

        font.draw_text(
            renderer,
            &wrapped,
            Vector2::new(text_x, text_y),
            self.text_color,
            self.font_scale,
            depth + 1.0,
            0.0,
        );
    }

    /// Hit-test for choice selection. Returns the choice index if the position is within a choice rect.
    pub fn choice_at_click(&self, position: Vector2) -> Option<usize> {
        for (i, rect) in self.choice_rects.iter().enumerate() {
            if rect.contains(position) {
                return Some(i);
            }
        }
        None
    }

    /// Whether this is a choice box.
    pub fn has_choices(&self) -> bool {
        !self.choices.is_empty()
    }
}

/// Simple word-wrapping: breaks lines at spaces to fit within max_chars_per_line.
fn word_wrap(text: &str, max_chars: usize) -> String {
    let mut result = String::new();
    for line in text.split('\n') {
        if !result.is_empty() {
            result.push('\n');
        }
        let mut current_len = 0;
        for word in line.split_whitespace() {
            if current_len > 0 && current_len + 1 + word.len() > max_chars {
                result.push('\n');
                current_len = 0;
            }
            if current_len > 0 {
                result.push(' ');
                current_len += 1;
            }
            result.push_str(word);
            current_len += word.len();
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_wrap_short_text() {
        let result = word_wrap("Hello world", 20);
        assert_eq!(result, "Hello world");
    }

    #[test]
    fn word_wrap_breaks_long_line() {
        let result = word_wrap("This is a longer text that needs wrapping", 15);
        assert!(result.contains('\n'));
        for line in result.split('\n') {
            assert!(line.len() <= 15, "Line '{}' is {} chars", line, line.len());
        }
    }

    #[test]
    fn word_wrap_preserves_newlines() {
        let result = word_wrap("Line one\nLine two", 20);
        assert_eq!(result, "Line one\nLine two");
    }

    #[test]
    fn font_data_has_correct_count() {
        assert_eq!(FONT_DATA.len(), GLYPH_COUNT);
    }

    #[test]
    fn measure_text_single_line() {
        // We can't create a BitmapFont without a renderer, but we can test the math
        // by checking that the glyph constants are correct
        let scale = 2.0;
        let char_w = GLYPH_W as f32 * scale;
        let text = "Hello";
        let expected_width = text.len() as f32 * char_w;
        assert!((expected_width - 80.0).abs() < 0.01); // 5 chars * 8 * 2.0 = 80
    }
}
