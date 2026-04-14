use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::config::{AudioConfig, CustomSettingDef, DisplayConfig};

/// A setting value -- used for custom developer settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SettingValue {
    Bool(bool),
    Int(i32),
    Text(String),
}

/// Player settings -- deserialized from settings.toml.
/// Uses nested `[display]`, `[audio]`, `[custom]` sections to match the spec.
/// All fields are optional. None means "use project/engine default".
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayerSettings {
    #[serde(default)]
    pub display: PlayerDisplaySettings,
    #[serde(default)]
    pub audio: PlayerAudioSettings,
    #[serde(default)]
    pub custom: HashMap<String, SettingValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
}

/// Player display settings (nested under `[display]` in settings.toml).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayerDisplaySettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fullscreen: Option<bool>,
}

/// Player audio settings (nested under `[audio]` in settings.toml).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayerAudioSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music_volume: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sfx_volume: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_volume: Option<u32>,
}

impl PlayerSettings {
    /// Serialize to TOML string.
    pub fn to_toml(&self) -> Result<String, String> {
        toml::to_string_pretty(self).map_err(|e| format!("Failed to serialize settings: {e}"))
    }

    /// Deserialize from TOML string.
    pub fn from_toml(toml_str: &str) -> Result<Self, String> {
        toml::from_str(toml_str).map_err(|e| format!("Failed to parse settings: {e}"))
    }

    /// Load from a file, returning defaults if the file doesn't exist.
    pub fn load_from_file(path: &std::path::Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(contents) => {
                Self::from_toml(&contents).unwrap_or_else(|e| {
                    log::warn!("Corrupt settings.toml, using defaults: {e}");
                    Self::default()
                })
            }
            Err(_) => Self::default(),
        }
    }

    /// Save to a file.
    pub fn save_to_file(&self, path: &std::path::Path) -> Result<(), String> {
        let toml_str = self.to_toml()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {e}"))?;
        }
        std::fs::write(path, toml_str)
            .map_err(|e| format!("Failed to write settings: {e}"))
    }
}

/// The merged result of engine defaults + project config + player settings.
pub struct ResolvedSettings {
    display_width: u32,
    display_height: u32,
    fullscreen: bool,
    music_volume: u32,
    sfx_volume: u32,
    voice_volume: u32,
    custom: HashMap<String, SettingValue>,
}

impl ResolvedSettings {
    /// Merge three layers: engine defaults (hardcoded) -> project config -> player settings.
    /// Custom settings use definitions from project config for defaults.
    pub fn merge(
        project_display: &DisplayConfig,
        project_audio: &AudioConfig,
        player: &PlayerSettings,
        custom_defs: &[CustomSettingDef],
    ) -> Self {
        // Build custom settings: start with defaults from defs, then overlay player
        let mut custom = HashMap::new();
        for def in custom_defs {
            let default_value = parse_setting_default(&def.setting_type, &def.default);
            custom.insert(def.id.clone(), default_value);
        }
        for (k, v) in &player.custom {
            custom.insert(k.clone(), v.clone());
        }

        Self {
            display_width: player.display.width.unwrap_or(project_display.width),
            display_height: player.display.height.unwrap_or(project_display.height),
            fullscreen: player.display.fullscreen.unwrap_or(project_display.fullscreen),
            music_volume: player.audio.music_volume.unwrap_or(project_audio.music_volume),
            sfx_volume: player.audio.sfx_volume.unwrap_or(project_audio.sfx_volume),
            voice_volume: player.audio.voice_volume.unwrap_or(100),
            custom,
        }
    }

    pub fn display_width(&self) -> u32 { self.display_width }
    pub fn display_height(&self) -> u32 { self.display_height }
    pub fn fullscreen(&self) -> bool { self.fullscreen }
    pub fn music_volume(&self) -> u32 { self.music_volume }
    pub fn sfx_volume(&self) -> u32 { self.sfx_volume }
    pub fn voice_volume(&self) -> u32 { self.voice_volume }

    pub fn get_custom(&self, id: &str) -> Option<SettingValue> {
        self.custom.get(id).cloned()
    }

    /// Update a display setting (used by options menu).
    pub fn set_display(&mut self, width: u32, height: u32, fullscreen: bool) {
        self.display_width = width;
        self.display_height = height;
        self.fullscreen = fullscreen;
    }

    /// Update a volume setting.
    pub fn set_music_volume(&mut self, vol: u32) { self.music_volume = vol; }
    pub fn set_sfx_volume(&mut self, vol: u32) { self.sfx_volume = vol; }
    pub fn set_voice_volume(&mut self, vol: u32) { self.voice_volume = vol; }

    /// Update a custom setting.
    pub fn set_custom(&mut self, id: &str, value: SettingValue) {
        self.custom.insert(id.to_string(), value);
    }

    /// Export current state back to a PlayerSettings for saving.
    pub fn to_player_settings(&self) -> PlayerSettings {
        PlayerSettings {
            display: PlayerDisplaySettings {
                width: Some(self.display_width),
                height: Some(self.display_height),
                fullscreen: Some(self.fullscreen),
            },
            audio: PlayerAudioSettings {
                music_volume: Some(self.music_volume),
                sfx_volume: Some(self.sfx_volume),
                voice_volume: Some(self.voice_volume),
            },
            custom: self.custom.clone(),
            locale: None,
        }
    }
}

/// Parse a default value string into a SettingValue based on setting type.
fn parse_setting_default(setting_type: &str, default: &str) -> SettingValue {
    match setting_type {
        "toggle" => SettingValue::Bool(default.parse::<bool>().unwrap_or(false)),
        "slider" => SettingValue::Int(default.parse::<i32>().unwrap_or(0)),
        "choice" => SettingValue::Text(default.to_string()),
        _ => SettingValue::Text(default.to_string()),
    }
}
