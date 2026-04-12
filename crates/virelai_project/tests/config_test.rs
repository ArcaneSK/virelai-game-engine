use virelai_project::config::ProjectConfig;

#[test]
fn parse_full_config() {
    let toml_str = r#"
[project]
name = "Test Game"
version = "0.1.0"
start_room = "tavern"

[display]
width = 1920
height = 1080
fullscreen = true

[audio]
music_volume = 80
sfx_volume = 90

[paths]
rooms = "my_rooms"
dialogs = "my_dialogs"
items = "my_items"
art = "my_art"
audio = "my_audio"
saves = "my_saves"

[menu_theme]
bg_color = [0.0, 0.0, 0.0, 0.8]
panel_color = [0.1, 0.05, 0.05, 1.0]
text_color = [1.0, 0.9, 0.7, 1.0]
highlight_color = [1.0, 0.8, 0.2, 1.0]
font_scale = 2.5
font = "art/ui/my_custom_font.png"
font_glyph_width = 8
font_glyph_height = 12

[[custom_settings]]
id = "text_speed"
name = "Text Speed"
type = "slider"
min = 1
max = 10
default = "5"

[[custom_settings]]
id = "subtitles"
name = "Subtitles"
type = "toggle"
default = "true"

[[custom_settings]]
id = "difficulty"
name = "Difficulty"
type = "choice"
options = ["Easy", "Normal", "Hard"]
default = "Normal"

[build]
compress_saves = true
"#;
    let config: ProjectConfig = toml::from_str(toml_str).expect("Failed to parse full config");
    assert_eq!(config.project.name, "Test Game");
    assert_eq!(config.project.version, "0.1.0");
    assert_eq!(config.project.start_room, "tavern");
    assert_eq!(config.display.width, 1920);
    assert_eq!(config.display.height, 1080);
    assert!(config.display.fullscreen);
    assert_eq!(config.audio.music_volume, 80);
    assert_eq!(config.audio.sfx_volume, 90);
    assert_eq!(config.paths.rooms, "my_rooms");
    assert_eq!(config.paths.dialogs, "my_dialogs");
    assert_eq!(config.paths.items, "my_items");
    assert_eq!(config.paths.art, "my_art");
    assert_eq!(config.paths.audio, "my_audio");
    assert_eq!(config.paths.saves, "my_saves");
    assert_eq!(config.menu_theme.font_scale, 2.5);
    assert_eq!(config.menu_theme.font.as_deref(), Some("art/ui/my_custom_font.png"));
    assert_eq!(config.menu_theme.font_glyph_width, Some(8));
    assert_eq!(config.menu_theme.font_glyph_height, Some(12));
    assert_eq!(config.custom_settings.len(), 3);
    assert_eq!(config.custom_settings[0].id, "text_speed");
    assert_eq!(config.custom_settings[0].setting_type, "slider");
    assert_eq!(config.custom_settings[0].min, Some(1));
    assert_eq!(config.custom_settings[0].max, Some(10));
    assert_eq!(config.custom_settings[1].setting_type, "toggle");
    assert_eq!(config.custom_settings[2].setting_type, "choice");
    assert_eq!(config.custom_settings[2].options, vec!["Easy", "Normal", "Hard"]);
    assert!(config.build.compress_saves);
}

#[test]
fn parse_minimal_config() {
    let toml_str = r#"
[project]
name = "Minimal"
"#;
    let config: ProjectConfig = toml::from_str(toml_str).expect("Failed to parse minimal config");
    assert_eq!(config.project.name, "Minimal");
    assert_eq!(config.project.version, "");
    assert_eq!(config.project.start_room, "");
    // All display/audio fields should be defaults
    assert_eq!(config.display.width, 1280);
    assert_eq!(config.display.height, 720);
    assert!(!config.display.fullscreen);
    assert_eq!(config.audio.music_volume, 100);
    assert_eq!(config.audio.sfx_volume, 100);
    // Paths should be defaults
    assert_eq!(config.paths.rooms, "data/rooms");
    assert_eq!(config.paths.dialogs, "dialogs");
    assert_eq!(config.paths.items, "data/items");
    assert_eq!(config.paths.art, "art");
    assert_eq!(config.paths.audio, "audio");
    assert_eq!(config.paths.saves, "saves");
    // No custom settings
    assert!(config.custom_settings.is_empty());
    // Build defaults
    assert!(!config.build.compress_saves);
}

#[test]
fn defaults_work_for_all_sections() {
    // Completely empty except a project name -- everything else defaults
    let toml_str = "[project]\nname = \"Defaults\"";
    let config: ProjectConfig = toml::from_str(toml_str).expect("Failed to parse defaults config");
    assert_eq!(config.project.name, "Defaults");
    assert_eq!(config.menu_theme.font_scale, 2.0);
    assert!(config.menu_theme.font.is_none());
    assert!(config.menu_theme.font_glyph_width.is_none());
    assert!(config.menu_theme.font_glyph_height.is_none());
}

#[test]
fn parse_ai_config_section() {
    let toml_str = r#"
[project]
name = "AI Game"

[ai]
enabled = true
base_url = "https://api.example.com/v1"
model = "gpt-4o"
api_key_env = "MY_API_KEY"
timeout_secs = 10
max_tokens = 400
"#;
    let config: ProjectConfig = toml::from_str(toml_str).expect("Failed to parse ai config");
    assert!(config.ai.enabled);
    assert_eq!(config.ai.base_url, "https://api.example.com/v1");
    assert_eq!(config.ai.model, "gpt-4o");
    assert_eq!(config.ai.api_key_env, "MY_API_KEY");
    assert_eq!(config.ai.timeout_secs, 10);
    assert_eq!(config.ai.max_tokens, 400);
}

#[test]
fn ai_config_defaults_without_section() {
    let toml_str = "[project]\nname = \"No AI\"";
    let config: ProjectConfig = toml::from_str(toml_str).expect("Failed to parse config");
    // AI is disabled by default
    assert!(!config.ai.enabled);
    assert_eq!(config.ai.base_url, "https://api.openai.com/v1");
    assert_eq!(config.ai.model, "gpt-4-turbo");
    assert_eq!(config.ai.api_key_env, "OPENAI_API_KEY");
    assert_eq!(config.ai.timeout_secs, 5);
    assert_eq!(config.ai.max_tokens, 200);
}
