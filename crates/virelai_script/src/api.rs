use std::collections::HashMap;

/// Snapshot of engine state captured before event dispatch.
/// Read-only -- scripts read from here, writes go to the action buffer.
#[derive(Debug, Clone)]
pub struct EngineContextSnapshot {
    pub flags: Vec<(String, bool)>,
    pub inventory: Vec<String>,
    pub dialog_active: bool,
    pub dialog_node: Option<DialogNodeSnapshot>,
    pub current_room: String,
    pub hotspots: Vec<(String, String)>,  // (id, display_name)
    pub camera_position: (f32, f32),
    pub animation_state: String,
    pub player_position: (f32, f32),
}

/// Snapshot of the current dialog node for script reads.
#[derive(Debug, Clone)]
pub struct DialogNodeSnapshot {
    pub node_id: String,
    pub text: String,
}

impl EngineContextSnapshot {
    /// Get a flag value by name.
    pub fn get_flag(&self, name: &str) -> Option<bool> {
        self.flags.iter().find(|(k, _)| k == name).map(|(_, v)| *v)
    }

    /// Check if an item is in inventory.
    pub fn has_item(&self, item_id: &str) -> bool {
        self.inventory.iter().any(|i| i == item_id)
    }

    /// Get all flags as a HashMap (for Python dict conversion).
    pub fn flags_map(&self) -> HashMap<String, bool> {
        self.flags.iter().cloned().collect()
    }

    /// Get hotspot display name by ID.
    pub fn get_hotspot(&self, hotspot_id: &str) -> Option<&str> {
        self.hotspots.iter()
            .find(|(id, _)| id == hotspot_id)
            .map(|(_, name)| name.as_str())
    }

    /// Get all hotspot IDs.
    pub fn hotspot_names(&self) -> Vec<String> {
        self.hotspots.iter().map(|(id, _)| id.clone()).collect()
    }
}
