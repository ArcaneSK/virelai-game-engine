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
}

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
    pub nodes: Vec<DialogNode>,
}

impl DialogFile {
    pub fn from_toml(toml_str: &str) -> Result<Self, String> {
        toml::from_str(toml_str).map_err(|e| format!("Failed to parse dialog TOML: {e}"))
    }

    pub fn find_node(&self, id: &str) -> Option<&DialogNode> {
        self.nodes.iter().find(|n| n.id == id)
    }
}
