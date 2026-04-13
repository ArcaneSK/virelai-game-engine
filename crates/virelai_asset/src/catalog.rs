use std::path::{Path, PathBuf};

/// The type of an asset in the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetType {
    Room,
    Dialog,
    Item,
    Texture,
    Audio,
    Script,
    Plugin,
    LocaleTable,
}

/// A single asset entry in the catalog.
#[derive(Debug, Clone)]
pub struct AssetEntry {
    /// Absolute path on disk.
    pub path: PathBuf,
    /// Path relative to project root (always uses forward slashes).
    pub relative_path: String,
    /// Asset type, classified by extension and directory.
    pub asset_type: AssetType,
}

/// All directory paths needed for asset scanning.
/// Used by scan() and rescan() instead of positional parameters.
pub struct ScanDirs {
    pub project_root: PathBuf,
    pub rooms: PathBuf,
    pub dialogs: PathBuf,
    pub items: PathBuf,
    pub art: PathBuf,
    pub audio: PathBuf,
    pub scripts: PathBuf,
    pub plugins: PathBuf,
    pub locales: PathBuf,
}

/// In-memory catalog of all project assets, organized by type.
pub struct AssetCatalog {
    entries: Vec<AssetEntry>,
}

impl AssetCatalog {
    /// Scan project directories and classify files by extension and location.
    pub fn scan(dirs: &ScanDirs) -> Self {
        let mut entries = Vec::new();
        Self::scan_dir(&dirs.project_root, &dirs.rooms, "ron", AssetType::Room, &mut entries);
        Self::scan_dir(&dirs.project_root, &dirs.dialogs, "toml", AssetType::Dialog, &mut entries);
        Self::scan_dir(&dirs.project_root, &dirs.items, "toml", AssetType::Item, &mut entries);
        Self::scan_dir(&dirs.project_root, &dirs.art, "png", AssetType::Texture, &mut entries);
        Self::scan_dir(&dirs.project_root, &dirs.audio, "ogg", AssetType::Audio, &mut entries);
        Self::scan_dir(&dirs.project_root, &dirs.scripts, "py", AssetType::Script, &mut entries);
        Self::scan_plugin_manifests(&dirs.project_root, &dirs.plugins, &mut entries);
        Self::scan_dir(&dirs.project_root, &dirs.locales, "toml", AssetType::LocaleTable, &mut entries);
        Self { entries }
    }

    /// Re-scan directories to pick up new/removed files.
    pub fn rescan(&mut self, dirs: &ScanDirs) {
        self.entries.clear();
        Self::scan_dir(&dirs.project_root, &dirs.rooms, "ron", AssetType::Room, &mut self.entries);
        Self::scan_dir(&dirs.project_root, &dirs.dialogs, "toml", AssetType::Dialog, &mut self.entries);
        Self::scan_dir(&dirs.project_root, &dirs.items, "toml", AssetType::Item, &mut self.entries);
        Self::scan_dir(&dirs.project_root, &dirs.art, "png", AssetType::Texture, &mut self.entries);
        Self::scan_dir(&dirs.project_root, &dirs.audio, "ogg", AssetType::Audio, &mut self.entries);
        Self::scan_dir(&dirs.project_root, &dirs.scripts, "py", AssetType::Script, &mut self.entries);
        Self::scan_plugin_manifests(&dirs.project_root, &dirs.plugins, &mut self.entries);
        Self::scan_dir(&dirs.project_root, &dirs.locales, "toml", AssetType::LocaleTable, &mut self.entries);
    }

    /// List all assets of a given type.
    pub fn list(&self, asset_type: AssetType) -> Vec<&AssetEntry> {
        self.entries.iter().filter(|e| e.asset_type == asset_type).collect()
    }

    /// Find an asset by its relative path (forward-slash normalized).
    pub fn find(&self, relative_path: &str) -> Option<&AssetEntry> {
        self.entries.iter().find(|e| e.relative_path == relative_path)
    }

    /// Add entries from an additional directory (e.g., plugin data dirs).
    pub fn scan_additional_dir(
        project_root: &Path,
        dir: &Path,
        extension: &str,
        asset_type: AssetType,
        catalog: &mut AssetCatalog,
    ) {
        Self::scan_dir(project_root, dir, extension, asset_type, &mut catalog.entries);
    }

    /// Total number of cataloged assets.
    pub fn count(&self) -> usize {
        self.entries.len()
    }

    /// Return all entries in the catalog.
    pub fn all_entries(&self) -> &[AssetEntry] {
        &self.entries
    }

    /// Walk a directory, adding files matching the extension as the given type.
    fn scan_dir(
        project_root: &Path,
        dir: &Path,
        extension: &str,
        asset_type: AssetType,
        entries: &mut Vec<AssetEntry>,
    ) {
        if !dir.is_dir() {
            return;
        }
        Self::walk_dir(project_root, dir, extension, asset_type, entries);
    }

    /// Scan `plugins/*/plugin.toml` to discover plugin manifests.
    fn scan_plugin_manifests(
        project_root: &Path,
        plugins_dir: &Path,
        entries: &mut Vec<AssetEntry>,
    ) {
        if !plugins_dir.is_dir() {
            return;
        }
        let read_dir = match std::fs::read_dir(plugins_dir) {
            Ok(d) => d,
            Err(_) => return,
        };
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let manifest = path.join("plugin.toml");
                if manifest.is_file() {
                    if let Ok(rel) = manifest.strip_prefix(project_root) {
                        let relative_path = rel.to_string_lossy().replace('\\', "/");
                        entries.push(AssetEntry {
                            path: manifest,
                            relative_path,
                            asset_type: AssetType::Plugin,
                        });
                    }
                }
            }
        }
    }

    fn walk_dir(
        project_root: &Path,
        dir: &Path,
        extension: &str,
        asset_type: AssetType,
        entries: &mut Vec<AssetEntry>,
    ) {
        let read_dir = match std::fs::read_dir(dir) {
            Ok(d) => d,
            Err(_) => return,
        };
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.is_dir() {
                Self::walk_dir(project_root, &path, extension, asset_type, entries);
            } else if path.extension().and_then(|e| e.to_str()) == Some(extension) {
                if let Ok(rel) = path.strip_prefix(project_root) {
                    let relative_path = rel.to_string_lossy().replace('\\', "/");
                    entries.push(AssetEntry {
                        path: path.clone(),
                        relative_path,
                        asset_type,
                    });
                }
            }
        }
    }
}
