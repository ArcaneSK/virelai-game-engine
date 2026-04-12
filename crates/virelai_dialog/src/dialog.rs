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
}

#[derive(Debug, Clone, Deserialize)]
pub struct DialogChoice {
    pub text: String,
    pub next: String,
    #[serde(default)]
    pub requires: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DialogNode {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: NodeType,
    pub text: String,
    #[serde(default)]
    pub choices: Vec<DialogChoice>,
    #[serde(default)]
    pub next: Option<String>,
    #[serde(default)]
    pub sets: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DialogFile {
    pub meta: DialogMeta,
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
