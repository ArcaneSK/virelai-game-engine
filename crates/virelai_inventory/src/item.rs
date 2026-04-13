use serde::Deserialize;

/// Definition of an item's properties.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
}

/// Defines how two items can be combined.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemCombination {
    pub with: String,
    pub result: String,
    pub text: String,
}

/// Defines how an item can be used on a hotspot.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemUseOn {
    pub hotspot: String,
    pub text: String,
    #[serde(default)]
    pub sets: Vec<String>,
    #[serde(default)]
    pub removes_item: bool,
}

/// A complete item file with definition, combinations, and use_on entries.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemFile {
    pub item: ItemDef,
    #[serde(default)]
    pub combinations: Vec<ItemCombination>,
    #[serde(default)]
    pub use_on: Vec<ItemUseOn>,
}

impl ItemFile {
    /// Parse an item file from a TOML string.
    pub fn from_toml(toml_str: &str) -> Result<Self, String> {
        toml::from_str(toml_str).map_err(|e| format!("Failed to parse item TOML: {e}"))
    }

    /// Parse an item file from raw bytes (UTF-8 TOML).
    pub fn from_toml_bytes(bytes: &[u8]) -> Result<Self, String> {
        let s = std::str::from_utf8(bytes)
            .map_err(|e| format!("Invalid UTF-8 in item data: {e}"))?;
        Self::from_toml(s)
    }
}
