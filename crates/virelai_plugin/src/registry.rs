use std::path::PathBuf;
use crate::manifest::PluginManifest;

/// A successfully loaded plugin.
#[derive(Debug, Clone)]
pub struct LoadedPlugin {
    pub manifest: PluginManifest,
    pub root_dir: PathBuf,
}

/// Registry of all loaded plugins.
pub struct PluginRegistry {
    plugins: Vec<LoadedPlugin>,
}

impl PluginRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self { plugins: Vec::new() }
    }

    /// Load all plugins from the given directory.
    /// Returns a list of errors for plugins that failed to load (the rest are loaded).
    pub fn load_all(
        plugins_dir: &std::path::Path,
        engine_version: &str,
        strict_versions: bool,
    ) -> (Self, Vec<String>) {
        let mut errors = Vec::new();
        let discovered = crate::loader::discover_plugins(plugins_dir);

        // Parse manifests
        let mut parsed: Vec<(PluginManifest, PathBuf)> = Vec::new();
        for plugin_dir in discovered {
            let manifest_path = plugin_dir.join("plugin.toml");
            let contents = match std::fs::read_to_string(&manifest_path) {
                Ok(c) => c,
                Err(e) => {
                    errors.push(format!("Failed to read {}: {e}", manifest_path.display()));
                    continue;
                }
            };
            let manifest = match PluginManifest::from_toml(&contents) {
                Ok(m) => m,
                Err(e) => {
                    errors.push(format!("Plugin at {}: {e}", plugin_dir.display()));
                    continue;
                }
            };

            // Version check
            if !manifest.is_compatible(engine_version) {
                let msg = format!(
                    "Plugin '{}' requires engine {} but running {}",
                    manifest.name, manifest.engine_version, engine_version
                );
                if strict_versions {
                    errors.push(msg);
                    continue;
                } else {
                    log::warn!("{}", msg);
                }
            }

            parsed.push((manifest, plugin_dir));
        }

        // Resolve dependency order (topological sort)
        // Returns partial order + errors for skipped/cycle plugins
        let (ordered, resolve_errors) = Self::resolve_order(&parsed);
        errors.extend(resolve_errors);

        let mut registry = Self::new();
        // Check for namespace collisions and warn
        Self::check_collisions(&ordered);
        for (manifest, root_dir) in ordered {
            log::info!("Loaded plugin: {} v{}", manifest.name, manifest.version);
            registry.plugins.push(LoadedPlugin { manifest, root_dir });
        }
        (registry, errors)
    }

    /// Topological sort of plugins by dependency order.
    /// Returns the successfully ordered plugins and a list of errors.
    /// Plugins with missing dependencies are skipped (along with anything
    /// that transitively depends on them). Cycle participants are also
    /// reported as errors but non-cycle plugins are still returned.
    fn resolve_order(
        plugins: &[(PluginManifest, PathBuf)],
    ) -> (Vec<(PluginManifest, PathBuf)>, Vec<String>) {
        use std::collections::{HashMap, HashSet, VecDeque};

        let name_map: HashMap<&str, usize> = plugins
            .iter()
            .enumerate()
            .map(|(i, (m, _))| (m.name.as_str(), i))
            .collect();

        let n = plugins.len();
        let mut errors = Vec::new();

        // --- Phase 1: skip plugins with missing dependencies (transitively) ---
        let mut skipped: HashSet<usize> = HashSet::new();

        // First pass: mark plugins whose dependency is not installed
        for (i, (manifest, _)) in plugins.iter().enumerate() {
            for dep_name in &manifest.dependencies {
                if !name_map.contains_key(dep_name.as_str()) {
                    errors.push(format!(
                        "Plugin '{}' skipped: depends on '{}' which is not installed",
                        manifest.name, dep_name
                    ));
                    skipped.insert(i);
                }
            }
        }

        // Transitive pass: skip anything that depends on a skipped plugin
        let mut changed = true;
        while changed {
            changed = false;
            for (i, (manifest, _)) in plugins.iter().enumerate() {
                if skipped.contains(&i) {
                    continue;
                }
                for dep_name in &manifest.dependencies {
                    if let Some(&dep_idx) = name_map.get(dep_name.as_str()) {
                        if skipped.contains(&dep_idx) {
                            errors.push(format!(
                                "Plugin '{}' skipped: depends on skipped plugin '{}'",
                                manifest.name, dep_name
                            ));
                            skipped.insert(i);
                            changed = true;
                            break;
                        }
                    }
                }
            }
        }

        // --- Phase 2: topological sort on remaining plugins ---
        let active: Vec<usize> = (0..n).filter(|i| !skipped.contains(i)).collect();
        let active_set: HashSet<usize> = active.iter().copied().collect();

        let mut in_degree = vec![0usize; n];
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];

        for &i in &active {
            let manifest = &plugins[i].0;
            for dep_name in &manifest.dependencies {
                if let Some(&dep_idx) = name_map.get(dep_name.as_str()) {
                    if active_set.contains(&dep_idx) {
                        adj[dep_idx].push(i);
                        in_degree[i] += 1;
                    }
                }
            }
        }

        // Kahn's algorithm
        let mut queue: VecDeque<usize> = active.iter()
            .copied()
            .filter(|&i| in_degree[i] == 0)
            .collect();
        let mut order: Vec<usize> = Vec::with_capacity(active.len());

        while let Some(node) = queue.pop_front() {
            order.push(node);
            for &neighbor in &adj[node] {
                in_degree[neighbor] -= 1;
                if in_degree[neighbor] == 0 {
                    queue.push_back(neighbor);
                }
            }
        }

        // Any active plugin not in order is part of a cycle
        if order.len() != active.len() {
            let cycle_names: Vec<&str> = active.iter()
                .filter(|i| in_degree[**i] > 0)
                .map(|&i| plugins[i].0.name.as_str())
                .collect();
            errors.push(format!(
                "Circular plugin dependency detected among: {}",
                cycle_names.join(", ")
            ));
            // Return the partial order (non-cycle plugins) + errors
        }

        let result = order
            .into_iter()
            .map(|i| (plugins[i].0.clone(), plugins[i].1.clone()))
            .collect();

        (result, errors)
    }

    /// Warn about namespace collisions between plugins (informational only).
    fn check_collisions(plugins: &[(PluginManifest, PathBuf)]) {
        use std::collections::HashSet;
        let mut seen_scripts = HashSet::new();
        for (manifest, _root_dir) in plugins {
            for script in &manifest.provides.scripts {
                let filename = std::path::Path::new(script)
                    .file_name()
                    .map(|f| f.to_string_lossy().to_string())
                    .unwrap_or_default();
                if !seen_scripts.insert(filename.clone()) {
                    log::warn!(
                        "Plugin '{}' provides script '{}' which collides with another plugin",
                        manifest.name, filename
                    );
                }
            }
        }
    }

    /// All loaded plugins.
    pub fn list(&self) -> &[LoadedPlugin] {
        &self.plugins
    }

    /// Look up a plugin by name.
    pub fn get(&self, name: &str) -> Option<&LoadedPlugin> {
        self.plugins.iter().find(|p| p.manifest.name == name)
    }

    /// All script file paths from all loaded plugins (absolute paths).
    pub fn script_paths(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        for plugin in &self.plugins {
            for script_rel in &plugin.manifest.provides.scripts {
                paths.push(plugin.root_dir.join(script_rel));
            }
        }
        paths
    }

    /// All data directories from all plugins, tagged by type.
    /// Returns (AssetType-like tag, absolute path) pairs.
    /// The tag is a string: "rooms", "dialogs", "items".
    pub fn data_dirs(&self) -> Vec<(String, PathBuf)> {
        let mut dirs = Vec::new();
        for plugin in &self.plugins {
            for room_dir in &plugin.manifest.provides.rooms {
                dirs.push(("rooms".to_string(), plugin.root_dir.join(room_dir)));
            }
            for dialog_dir in &plugin.manifest.provides.dialogs {
                dirs.push(("dialogs".to_string(), plugin.root_dir.join(dialog_dir)));
            }
            for item_dir in &plugin.manifest.provides.items {
                dirs.push(("items".to_string(), plugin.root_dir.join(item_dir)));
            }
        }
        dirs
    }

    /// Number of loaded plugins.
    pub fn count(&self) -> usize {
        self.plugins.len()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}
