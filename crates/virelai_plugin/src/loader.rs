use std::path::{Path, PathBuf};

/// Discover plugin directories under `plugins_dir`.
/// Returns sorted list of directories that contain a `plugin.toml`.
pub fn discover_plugins(plugins_dir: &Path) -> Vec<PathBuf> {
    if !plugins_dir.is_dir() {
        return Vec::new();
    }
    let read_dir = match std::fs::read_dir(plugins_dir) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    let mut dirs: Vec<PathBuf> = read_dir
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.is_dir() && path.join("plugin.toml").is_file() {
                Some(path)
            } else {
                None
            }
        })
        .collect();
    dirs.sort();
    dirs
}
