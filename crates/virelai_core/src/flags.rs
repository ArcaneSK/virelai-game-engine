use std::collections::HashMap;

/// Stores boolean game flags. Flags default to false if not set.
pub struct FlagStore {
    flags: HashMap<String, bool>,
}

impl FlagStore {
    pub fn new() -> Self {
        Self {
            flags: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: &str, value: bool) {
        self.flags.insert(key.to_string(), value);
    }

    pub fn get(&self, key: &str) -> bool {
        self.flags.get(key).copied().unwrap_or(false)
    }

    pub fn check_all(&self, conditions: &[String]) -> bool {
        conditions.iter().all(|key| self.get(key))
    }

    /// Get a reference to all flags. Used for serialization (save system).
    pub fn all_flags(&self) -> &HashMap<String, bool> {
        &self.flags
    }
}

impl Default for FlagStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_and_get_flag() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        assert!(store.get("has_key"));
    }

    #[test]
    fn get_unknown_flag_returns_false() {
        let store = FlagStore::new();
        assert!(!store.get("nonexistent"));
    }

    #[test]
    fn check_all_empty_conditions_returns_true() {
        let store = FlagStore::new();
        let empty: Vec<String> = vec![];
        assert!(store.check_all(&empty));
    }

    #[test]
    fn check_all_met_conditions() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        store.set("talked_to_guard", true);
        let conditions = vec!["has_key".to_string(), "talked_to_guard".to_string()];
        assert!(store.check_all(&conditions));
    }

    #[test]
    fn check_all_unmet_conditions() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        let conditions = vec!["has_key".to_string(), "talked_to_guard".to_string()];
        assert!(!store.check_all(&conditions));
    }

    #[test]
    fn set_flag_to_false() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        assert!(store.get("has_key"));
        store.set("has_key", false);
        assert!(!store.get("has_key"));
    }

    #[test]
    fn all_flags_returns_all() {
        let mut store = FlagStore::new();
        store.set("a", true);
        store.set("b", false);
        let flags = store.all_flags();
        assert_eq!(flags.len(), 2);
        assert_eq!(flags.get("a"), Some(&true));
        assert_eq!(flags.get("b"), Some(&false));
    }
}
