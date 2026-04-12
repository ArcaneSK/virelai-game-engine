use serde::Deserialize;

/// Top-level project configuration, deserialized from project.toml.
/// All sections are optional with serde defaults.
#[derive(Debug, Clone, Deserialize)]
pub struct ProjectConfig {
    #[serde(default)]
    pub project: ProjectInfo,
    #[serde(default)]
    pub display: DisplayConfig,
    #[serde(default)]
    pub audio: AudioConfig,
    #[serde(default)]
    pub paths: PathsConfig,
    #[serde(default)]
    pub menu_theme: MenuTheme,
    #[serde(default)]
    pub custom_settings: Vec<CustomSettingDef>,
    #[serde(default)]
    pub build: BuildConfig,
}

/// Game identity metadata.
#[derive(Debug, Clone, Deserialize)]
pub struct ProjectInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub start_room: String,
}

impl Default for ProjectInfo {
    fn default() -> Self {
        Self {
            name: String::new(),
            version: String::new(),
            start_room: String::new(),
        }
    }
}

/// Display / window configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct DisplayConfig {
    #[serde(default = "default_width")]
    pub width: u32,
    #[serde(default = "default_height")]
    pub height: u32,
    #[serde(default)]
    pub fullscreen: bool,
}

fn default_width() -> u32 { 1280 }
fn default_height() -> u32 { 720 }

impl Default for DisplayConfig {
    fn default() -> Self {
        Self { width: 1280, height: 720, fullscreen: false }
    }
}

/// Audio volume configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct AudioConfig {
    #[serde(default = "default_volume")]
    pub music_volume: u32,
    #[serde(default = "default_volume")]
    pub sfx_volume: u32,
}

fn default_volume() -> u32 { 100 }

impl Default for AudioConfig {
    fn default() -> Self {
        Self { music_volume: 100, sfx_volume: 100 }
    }
}

/// Path configuration -- all relative to project root.
#[derive(Debug, Clone, Deserialize)]
pub struct PathsConfig {
    #[serde(default = "default_rooms_path")]
    pub rooms: String,
    #[serde(default = "default_dialogs_path")]
    pub dialogs: String,
    #[serde(default = "default_items_path")]
    pub items: String,
    #[serde(default = "default_art_path")]
    pub art: String,
    #[serde(default = "default_audio_path")]
    pub audio: String,
    #[serde(default = "default_saves_path")]
    pub saves: String,
}

fn default_rooms_path() -> String { "data/rooms".to_string() }
fn default_dialogs_path() -> String { "dialogs".to_string() }
fn default_items_path() -> String { "data/items".to_string() }
fn default_art_path() -> String { "art".to_string() }
fn default_audio_path() -> String { "audio".to_string() }
fn default_saves_path() -> String { "saves".to_string() }

impl Default for PathsConfig {
    fn default() -> Self {
        Self {
            rooms: default_rooms_path(),
            dialogs: default_dialogs_path(),
            items: default_items_path(),
            art: default_art_path(),
            audio: default_audio_path(),
            saves: default_saves_path(),
        }
    }
}

/// Menu theme configuration for the options menu.
#[derive(Debug, Clone, Deserialize)]
pub struct MenuTheme {
    #[serde(default = "default_bg_color")]
    pub bg_color: [f32; 4],
    #[serde(default = "default_panel_color")]
    pub panel_color: [f32; 4],
    #[serde(default = "default_text_color")]
    pub text_color: [f32; 4],
    #[serde(default = "default_highlight_color")]
    pub highlight_color: [f32; 4],
    #[serde(default = "default_font_scale")]
    pub font_scale: f32,
    /// Optional custom bitmap font atlas PNG path (relative to project root).
    /// If None, the built-in 8x8 pixel font is used.
    #[serde(default)]
    pub font: Option<String>,
    /// Glyph cell width in pixels (only used when `font` is Some).
    #[serde(default)]
    pub font_glyph_width: Option<u32>,
    /// Glyph cell height in pixels (only used when `font` is Some).
    #[serde(default)]
    pub font_glyph_height: Option<u32>,
}

fn default_bg_color() -> [f32; 4] { [0.0, 0.0, 0.0, 0.7] }
fn default_panel_color() -> [f32; 4] { [0.15, 0.1, 0.1, 0.95] }
fn default_text_color() -> [f32; 4] { [1.0, 1.0, 1.0, 1.0] }
fn default_highlight_color() -> [f32; 4] { [1.0, 0.85, 0.2, 1.0] }
fn default_font_scale() -> f32 { 2.0 }

impl Default for MenuTheme {
    fn default() -> Self {
        Self {
            bg_color: default_bg_color(),
            panel_color: default_panel_color(),
            text_color: default_text_color(),
            highlight_color: default_highlight_color(),
            font_scale: default_font_scale(),
            font: None,
            font_glyph_width: None,
            font_glyph_height: None,
        }
    }
}

/// A developer-defined custom setting in project.toml.
#[derive(Debug, Clone, Deserialize)]
pub struct CustomSettingDef {
    pub id: String,
    pub name: String,
    /// One of: "toggle", "slider", "choice"
    #[serde(rename = "type")]
    pub setting_type: String,
    #[serde(default)]
    pub min: Option<i32>,
    #[serde(default)]
    pub max: Option<i32>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub default: String,
}

/// Build configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct BuildConfig {
    #[serde(default)]
    pub compress_saves: bool,
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self { compress_saves: false }
    }
}
