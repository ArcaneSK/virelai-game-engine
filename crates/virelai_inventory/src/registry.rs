use std::collections::HashMap;
use crate::item::{ItemCombination, ItemDef, ItemFile, ItemUseOn};

/// Holds all loaded item definitions and provides lookup methods.
pub struct ItemRegistry {
    items: HashMap<String, ItemFile>,
}

impl ItemRegistry {
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
        }
    }

    /// Load an item from a TOML string.
    pub fn load_from_toml(&mut self, toml_str: &str) -> Result<String, String> {
        let file = ItemFile::from_toml(toml_str)?;
        let id = file.item.id.clone();
        self.items.insert(id.clone(), file);
        Ok(id)
    }

    /// Load an item from a TOML file on disk.
    pub fn load_file(&mut self, path: &std::path::Path) -> Result<String, String> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read item file {}: {e}", path.display()))?;
        self.load_from_toml(&contents)
    }

    /// Get an item's definition by ID.
    pub fn get(&self, id: &str) -> Option<&ItemDef> {
        self.items.get(id).map(|f| &f.item)
    }

    /// Find a combination between two items. Checks both directions (A+B and B+A).
    pub fn find_combination(&self, item_a: &str, item_b: &str) -> Option<&ItemCombination> {
        // Check A's combinations for B
        if let Some(file) = self.items.get(item_a) {
            if let Some(combo) = file.combinations.iter().find(|c| c.with == item_b) {
                return Some(combo);
            }
        }
        // Check B's combinations for A
        if let Some(file) = self.items.get(item_b) {
            if let Some(combo) = file.combinations.iter().find(|c| c.with == item_a) {
                return Some(combo);
            }
        }
        None
    }

    /// Get all use_on entries for an item. Used by validation to check cross-references.
    pub fn use_on_entries(&self, item_id: &str) -> &[ItemUseOn] {
        self.items.get(item_id).map(|f| f.use_on.as_slice()).unwrap_or(&[])
    }

    /// Find a use_on entry for an item on a specific hotspot.
    pub fn find_use_on(&self, item_id: &str, hotspot_id: &str) -> Option<&ItemUseOn> {
        self.items
            .get(item_id)
            .and_then(|file| file.use_on.iter().find(|u| u.hotspot == hotspot_id))
    }
}

impl Default for ItemRegistry {
    fn default() -> Self {
        Self::new()
    }
}
