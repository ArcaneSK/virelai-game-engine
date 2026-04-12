use std::collections::HashMap;
use std::path::Path;
use serde::{Deserialize, Serialize};

/// Metadata for a save file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveMeta {
    pub slot: usize,
    pub timestamp: String,
    pub game_version: String,
    pub engine_version: String,
}

/// The complete saved game state.
/// Uses raw data types (HashMap, Vec<String>) rather than engine types (FlagStore, Inventory)
/// to avoid coupling save format to engine internals.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub meta: SaveMeta,
    pub current_room_id: String,
    pub player_position: (f32, f32),
    pub flags: HashMap<String, bool>,
    pub inventory: Vec<String>,
}

/// Summary info for a save slot (used by list_saves).
#[derive(Debug, Clone)]
pub struct SaveSlotInfo {
    pub slot: usize,
    pub exists: bool,
    pub meta: Option<SaveMeta>,
}

/// Stateless save manager -- all methods are associated functions.
/// The saves directory is passed to each call.
pub struct SaveManager;

impl SaveManager {
    /// Save game data to a slot.
    /// If `compress` is true, writes `save_{slot}.ron.zst` (zstd compressed).
    /// Otherwise writes `save_{slot}.ron` (plain RON, human-readable).
    pub fn save(slot: usize, data: &SaveData, saves_dir: &Path, compress: bool) -> Result<(), String> {
        std::fs::create_dir_all(saves_dir)
            .map_err(|e| format!("Failed to create saves directory: {e}"))?;

        let ron_str = ron::ser::to_string_pretty(data, ron::ser::PrettyConfig::default())
            .map_err(|e| format!("Failed to serialize save data: {e}"))?;

        if compress {
            let path = saves_dir.join(format!("save_{slot}.ron.zst"));
            let compressed = zstd::encode_all(ron_str.as_bytes(), 3)
                .map_err(|e| format!("Failed to compress save data: {e}"))?;
            std::fs::write(&path, compressed)
                .map_err(|e| format!("Failed to write save file: {e}"))?;
        } else {
            let path = saves_dir.join(format!("save_{slot}.ron"));
            std::fs::write(&path, &ron_str)
                .map_err(|e| format!("Failed to write save file: {e}"))?;
        }

        Ok(())
    }

    /// Load game data from a slot. Auto-detects compressed vs plain format.
    /// Tries .ron.zst first, falls back to .ron.
    pub fn load(slot: usize, saves_dir: &Path) -> Result<SaveData, String> {
        let compressed_path = saves_dir.join(format!("save_{slot}.ron.zst"));
        let plain_path = saves_dir.join(format!("save_{slot}.ron"));

        if compressed_path.is_file() {
            let bytes = std::fs::read(&compressed_path)
                .map_err(|e| format!("Failed to read save file: {e}"))?;
            let decompressed = zstd::decode_all(bytes.as_slice())
                .map_err(|e| format!("Failed to decompress save file: {e}"))?;
            let ron_str = String::from_utf8(decompressed)
                .map_err(|e| format!("Save file is not valid UTF-8: {e}"))?;
            ron::from_str(&ron_str)
                .map_err(|e| format!("Failed to parse save file: {e}"))
        } else if plain_path.is_file() {
            let ron_str = std::fs::read_to_string(&plain_path)
                .map_err(|e| format!("Failed to read save file: {e}"))?;
            ron::from_str(&ron_str)
                .map_err(|e| format!("Failed to parse save file: {e}"))
        } else {
            Err(format!("No save file found for slot {slot}"))
        }
    }

    /// List all save slots found in the saves directory.
    pub fn list_saves(saves_dir: &Path) -> Vec<SaveSlotInfo> {
        let mut slots: HashMap<usize, SaveSlotInfo> = HashMap::new();

        if let Ok(entries) = std::fs::read_dir(saves_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                let slot = if let Some(rest) = name.strip_prefix("save_") {
                    let rest = rest.strip_suffix(".ron.zst").or_else(|| rest.strip_suffix(".ron"));
                    rest.and_then(|s| s.parse::<usize>().ok())
                } else {
                    None
                };

                if let Some(slot) = slot {
                    // Try to read the meta
                    let meta = Self::load(slot, saves_dir).ok().map(|d| d.meta);
                    slots.insert(slot, SaveSlotInfo { slot, exists: true, meta });
                }
            }
        }

        let mut result: Vec<_> = slots.into_values().collect();
        result.sort_by_key(|s| s.slot);
        result
    }

    /// Delete a save slot (removes both .ron and .ron.zst files).
    pub fn delete(slot: usize, saves_dir: &Path) -> Result<(), String> {
        let compressed_path = saves_dir.join(format!("save_{slot}.ron.zst"));
        let plain_path = saves_dir.join(format!("save_{slot}.ron"));

        let mut deleted = false;
        if compressed_path.is_file() {
            std::fs::remove_file(&compressed_path)
                .map_err(|e| format!("Failed to delete save file: {e}"))?;
            deleted = true;
        }
        if plain_path.is_file() {
            std::fs::remove_file(&plain_path)
                .map_err(|e| format!("Failed to delete save file: {e}"))?;
            deleted = true;
        }

        if deleted {
            Ok(())
        } else {
            Err(format!("No save file found for slot {slot}"))
        }
    }
}
