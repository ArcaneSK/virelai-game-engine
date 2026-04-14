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
    #[serde(default)]
    pub ai: AIConfig,
    #[serde(default)]
    pub localization: LocalizationConfig,
    #[serde(default)]
    pub plugins: PluginsConfig,
    #[serde(default)]
    pub voice: VoiceConfig,
}

/// Game identity metadata.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ProjectInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub start_room: String,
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
    #[serde(default = "default_scripts_path")]
    pub scripts: String,
    #[serde(default = "default_plugins_path")]
    pub plugins: String,
    #[serde(default = "default_locales_path")]
    pub locales: String,
}

fn default_rooms_path() -> String { "data/rooms".to_string() }
fn default_dialogs_path() -> String { "dialogs".to_string() }
fn default_items_path() -> String { "data/items".to_string() }
fn default_art_path() -> String { "art".to_string() }
fn default_audio_path() -> String { "audio".to_string() }
fn default_saves_path() -> String { "saves".to_string() }
fn default_scripts_path() -> String { "scripts".to_string() }
fn default_plugins_path() -> String { "plugins".to_string() }
fn default_locales_path() -> String { "locales".to_string() }

impl Default for PathsConfig {
    fn default() -> Self {
        Self {
            rooms: default_rooms_path(),
            dialogs: default_dialogs_path(),
            items: default_items_path(),
            art: default_art_path(),
            audio: default_audio_path(),
            saves: default_saves_path(),
            scripts: default_scripts_path(),
            plugins: default_plugins_path(),
            locales: default_locales_path(),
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
#[derive(Debug, Clone, Default, Deserialize)]
pub struct BuildConfig {
    #[serde(default)]
    pub compress_saves: bool,
}

/// AI dialog generation configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct AIConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_ai_base_url")]
    pub base_url: String,
    #[serde(default = "default_ai_model")]
    pub model: String,
    #[serde(default = "default_ai_key_env")]
    pub api_key_env: String,
    #[serde(default = "default_ai_timeout")]
    pub timeout_secs: u32,
    #[serde(default = "default_ai_max_tokens")]
    pub max_tokens: u32,
}

fn default_ai_base_url() -> String { "https://api.openai.com/v1".to_string() }
fn default_ai_model() -> String { "gpt-4-turbo".to_string() }
fn default_ai_key_env() -> String { "OPENAI_API_KEY".to_string() }
fn default_ai_timeout() -> u32 { 5 }
fn default_ai_max_tokens() -> u32 { 200 }

impl Default for AIConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            base_url: default_ai_base_url(),
            model: default_ai_model(),
            api_key_env: default_ai_key_env(),
            timeout_secs: default_ai_timeout(),
            max_tokens: default_ai_max_tokens(),
        }
    }
}

/// Localization configuration -- which locales the project supports.
#[derive(Debug, Clone, Deserialize)]
pub struct LocalizationConfig {
    #[serde(default = "default_locale")]
    pub default_locale: String,
    #[serde(default = "default_supported_locales")]
    pub supported_locales: Vec<String>,
}

fn default_locale() -> String { "en".to_string() }
fn default_supported_locales() -> Vec<String> { vec!["en".to_string()] }

impl Default for LocalizationConfig {
    fn default() -> Self {
        Self {
            default_locale: default_locale(),
            supported_locales: default_supported_locales(),
        }
    }
}

/// Plugin system configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct PluginsConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub strict_versions: bool,
}

fn default_true() -> bool { true }

impl Default for PluginsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            strict_versions: false,
        }
    }
}

/// Voice / TTS configuration.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VoiceConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub kokoro: KokoroConfig,
    #[serde(default)]
    pub api_tts: ApiTTSConfig,
    #[serde(default)]
    pub fallback: VoiceFallbackConfig,
}

/// Kokoro local TTS backend configuration.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct KokoroConfig {
    /// Path to the ONNX model file, relative to project root.
    #[serde(default)]
    pub model_path: Option<String>,
}

/// Remote API-based TTS backend configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct ApiTTSConfig {
    #[serde(default = "default_tts_base_url")]
    pub base_url: String,
    #[serde(default = "default_tts_api_key_env")]
    pub api_key_env: String,
    #[serde(default = "default_tts_model")]
    pub model: String,
}

fn default_tts_base_url() -> String { "https://api.openai.com/v1".to_string() }
fn default_tts_api_key_env() -> String { "OPENAI_API_KEY".to_string() }
fn default_tts_model() -> String { "tts-1".to_string() }

impl Default for ApiTTSConfig {
    fn default() -> Self {
        Self {
            base_url: default_tts_base_url(),
            api_key_env: default_tts_api_key_env(),
            model: default_tts_model(),
        }
    }
}

/// Fallback behavior when voice synthesis fails.
#[derive(Debug, Clone, Deserialize)]
pub struct VoiceFallbackConfig {
    /// If true, show text immediately without waiting for TTS. Default true.
    #[serde(default = "default_true")]
    pub show_text: bool,
}

impl Default for VoiceFallbackConfig {
    fn default() -> Self {
        Self { show_text: true }
    }
}

