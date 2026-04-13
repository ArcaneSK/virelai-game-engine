use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomDef {
    pub id: String,
    pub background_color: (f32, f32, f32, f32),
    pub layers: Vec<LayerDef>,
    pub walk_areas: Vec<WalkAreaDef>,
    pub walkbehinds: Vec<WalkbehindDef>,
    pub hotspots: Vec<HotspotDef>,
    pub exits: Vec<ExitDef>,
    pub music: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerDef {
    pub image: String,
    pub scroll_factor: f32,
    pub depth: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalkAreaDef {
    pub id: String,
    pub polygon: Vec<(f32, f32)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalkbehindDef {
    pub image: String,
    pub position: (f32, f32),
    pub baseline_y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotspotDef {
    pub id: String,
    pub name: String,
    pub region: (f32, f32, f32, f32),
    pub walk_to: Option<(f32, f32)>,
    pub actions: HashMap<String, String>,
    #[serde(default)]
    pub dialog_ref: Option<String>,
    #[serde(default)]
    pub pickup_item: Option<String>,
    #[serde(default)]
    pub visible_when: Vec<String>,
    #[serde(default)]
    pub interactable_when: Vec<String>,
    #[serde(default)]
    pub script_hooks: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExitDef {
    pub id: String,
    pub target_room: String,
    pub region: (f32, f32, f32, f32),
    pub transition: String,
}

impl RoomDef {
    pub fn from_ron(ron_str: &str) -> Result<Self, String> {
        ron::from_str(ron_str).map_err(|e| format!("Failed to parse room RON: {e}"))
    }

    pub fn to_ron(&self) -> Result<String, String> {
        ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())
            .map_err(|e| format!("Failed to serialize room: {e}"))
    }

    pub fn from_ron_bytes(bytes: &[u8]) -> Result<Self, String> {
        let s = std::str::from_utf8(bytes)
            .map_err(|e| format!("Invalid UTF-8 in room data: {e}"))?;
        Self::from_ron(s)
    }

    pub fn from_file(path: &std::path::Path) -> Result<Self, String> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        Self::from_ron(&contents)
    }
}
