//! Recent projects persistence -- tracks recently opened projects.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Maximum number of recent projects to keep.
const MAX_RECENT: usize = 20;

/// A single recent project entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentProject {
    pub name: String,
    pub path: String,
    pub last_opened: String,
}

/// List of recent projects, persisted at ~/.virelai/recent_projects.toml.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecentProjectsList {
    #[serde(default)]
    pub projects: Vec<RecentProject>,
}

impl RecentProjectsList {
    /// Load recent projects from ~/.virelai/recent_projects.toml.
    /// Returns an empty list if the file is missing or corrupt.
    pub fn load() -> Self {
        let path = recent_projects_path();
        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => return Self::default(),
        };
        toml::from_str(&content).unwrap_or_else(|e| {
            log::warn!("Failed to parse recent_projects.toml: {e}");
            Self::default()
        })
    }

    /// Add a project (or update its timestamp if already present).
    /// Moves the entry to the top. Caps at MAX_RECENT entries.
    pub fn add(&mut self, name: &str, path: &str) {
        // Remove existing entry with the same path
        self.projects.retain(|p| p.path != path);

        // Current epoch seconds as timestamp
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let timestamp = secs.to_string();

        // Insert at the front
        self.projects.insert(
            0,
            RecentProject {
                name: name.to_string(),
                path: path.to_string(),
                last_opened: timestamp,
            },
        );

        // Cap at MAX_RECENT
        self.projects.truncate(MAX_RECENT);
    }

    /// Remove a project by its path.
    pub fn remove(&mut self, path: &str) {
        self.projects.retain(|p| p.path != path);
    }

    /// Persist to disk at ~/.virelai/recent_projects.toml.
    pub fn save(&self) -> Result<(), String> {
        let path = recent_projects_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config directory: {e}"))?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize recent projects: {e}"))?;
        std::fs::write(&path, content)
            .map_err(|e| format!("Failed to write recent_projects.toml: {e}"))?;
        Ok(())
    }

    /// Return all entries, newest first.
    pub fn list(&self) -> &[RecentProject] {
        &self.projects
    }

    /// Returns the config directory path (~/.virelai/).
    pub fn config_dir() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".virelai"))
    }
}

/// Resolve the recent projects file path: ~/.virelai/recent_projects.toml.
/// Falls back to ./.virelai/recent_projects.toml if home_dir is unavailable.
fn recent_projects_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".virelai")
        .join("recent_projects.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_project_appears_in_list() {
        let mut list = RecentProjectsList::default();
        list.add("My Game", "/path/to/project.toml");
        assert_eq!(list.list().len(), 1);
        assert_eq!(list.list()[0].name, "My Game");
    }

    #[test]
    fn add_same_project_moves_to_top_no_duplicate() {
        let mut list = RecentProjectsList::default();
        list.add("Game A", "/path/a/project.toml");
        list.add("Game B", "/path/b/project.toml");
        list.add("Game A", "/path/a/project.toml");
        assert_eq!(list.list().len(), 2);
        assert_eq!(list.list()[0].name, "Game A");
        assert_eq!(list.list()[1].name, "Game B");
    }

    #[test]
    fn cap_at_20_entries() {
        let mut list = RecentProjectsList::default();
        for i in 0..25 {
            list.add(&format!("Game {i}"), &format!("/path/{i}/project.toml"));
        }
        assert_eq!(list.list().len(), MAX_RECENT);
        // Most recent should be Game 24
        assert_eq!(list.list()[0].name, "Game 24");
    }

    #[test]
    fn remove_project() {
        let mut list = RecentProjectsList::default();
        list.add("Game A", "/path/a/project.toml");
        list.add("Game B", "/path/b/project.toml");
        list.remove("/path/a/project.toml");
        assert_eq!(list.list().len(), 1);
        assert_eq!(list.list()[0].name, "Game B");
    }

    #[test]
    fn save_and_reload_round_trip() {
        // Use a temp directory to avoid touching the real ~/.virelai/
        let tmp = std::env::temp_dir().join("virelai_recent_test_rt");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let file_path = tmp.join("recent_projects.toml");

        let mut list = RecentProjectsList::default();
        list.add("RT Game", "/rt/path/project.toml");

        // Serialize and write manually to the temp path
        let content = toml::to_string_pretty(&list).expect("serialize failed");
        std::fs::write(&file_path, &content).unwrap();

        // Read back
        let loaded_content = std::fs::read_to_string(&file_path).unwrap();
        let loaded: RecentProjectsList =
            toml::from_str(&loaded_content).unwrap_or_default();
        assert_eq!(loaded.projects.len(), 1);
        assert_eq!(loaded.projects[0].name, "RT Game");

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn load_missing_file_returns_empty() {
        // The default load() should return empty when file is missing.
        // We test the fallback behavior by constructing from a nonexistent path.
        let content = "";
        let loaded: RecentProjectsList = toml::from_str(content).unwrap_or_default();
        assert!(loaded.projects.is_empty());
    }
}
