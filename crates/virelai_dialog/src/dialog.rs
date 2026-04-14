use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct DialogMeta {
    pub character_id: String,
    #[serde(default)]
    pub portrait: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeType {
    Say,
    Choice,
    Ai,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DialogChoice {
    pub text: String,
    pub next: String,
    #[serde(default)]
    pub requires: Vec<String>,
    /// Localization key for looking up translated choice text.
    /// Falls back to inline `text` if missing or no translation found.
    #[serde(default)]
    pub text_key: Option<String>,
}

fn default_enabled() -> bool { true }

#[derive(Debug, Clone, Deserialize)]
pub struct DialogNode {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: NodeType,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub choices: Vec<DialogChoice>,
    #[serde(default)]
    pub next: Option<String>,
    #[serde(default)]
    pub sets: Vec<String>,
    /// Fallback text when AI generation fails or is disabled.
    #[serde(default)]
    pub fallback: Option<String>,
    /// Constraints passed to the LLM in the system prompt.
    #[serde(default)]
    pub constraints: Option<String>,
    /// When false on an Ai node, AI is skipped and fallback is used. Default true.
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Localization key for looking up translated text in a StringTable.
    /// When set, the engine looks up this key first; falls back to inline `text`.
    #[serde(default)]
    pub text_key: Option<String>,
    /// Pre-recorded voice audio file path (relative to project audio dir).
    #[serde(default)]
    pub voice_file: Option<String>,
}

/// Voice profile for TTS synthesis of a character's dialog.
/// Defined in the dialog TOML file's [voice_profile] section.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VoiceProfile {
    /// TTS voice identifier (e.g. "alloy", "echo", or a Kokoro voice name).
    #[serde(default)]
    pub voice_id: String,
    /// Pitch adjustment in semitones. 0.0 = no change.
    #[serde(default)]
    pub pitch: f32,
    /// Speed multiplier. 1.0 = normal speed.
    #[serde(default = "default_speed")]
    pub speed: f32,
    /// Path to a voice clone sample WAV file (relative to project audio dir).
    #[serde(default)]
    pub clone_sample: Option<String>,
}

fn default_speed() -> f32 { 1.0 }

/// Character AI profile for AI-powered dialog generation.
/// Defined in the dialog TOML file's [ai_profile] section.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AIProfile {
    #[serde(default)]
    pub personality: String,
    #[serde(default)]
    pub speech_style: String,
    #[serde(default)]
    pub knowledge: Vec<String>,
    #[serde(default)]
    pub secrets: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DialogFile {
    pub meta: DialogMeta,
    #[serde(default)]
    pub ai_profile: Option<AIProfile>,
    #[serde(default)]
    pub voice_profile: Option<VoiceProfile>,
    pub nodes: Vec<DialogNode>,
}

impl DialogFile {
    pub fn from_toml(toml_str: &str) -> Result<Self, String> {
        toml::from_str(toml_str).map_err(|e| format!("Failed to parse dialog TOML: {e}"))
    }

    pub fn from_toml_bytes(bytes: &[u8]) -> Result<Self, String> {
        let s = std::str::from_utf8(bytes)
            .map_err(|e| format!("Invalid UTF-8 in dialog data: {e}"))?;
        Self::from_toml(s)
    }

    pub fn find_node(&self, id: &str) -> Option<&DialogNode> {
        self.nodes.iter().find(|n| n.id == id)
    }
}
