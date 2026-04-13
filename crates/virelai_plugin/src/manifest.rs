use serde::Deserialize;

/// What a plugin provides — which scripts and data directories it adds.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PluginProvides {
    #[serde(default)]
    pub scripts: Vec<String>,
    #[serde(default)]
    pub rooms: Vec<String>,
    #[serde(default)]
    pub dialogs: Vec<String>,
    #[serde(default)]
    pub items: Vec<String>,
}

/// Manifest for a plugin, deserialized from plugin.toml.
/// The TOML wraps these fields under a [plugin] table.
#[derive(Debug, Clone, Deserialize)]
struct PluginToml {
    plugin: PluginManifestInner,
    #[serde(default)]
    provides: PluginProvides,
}

#[derive(Debug, Clone, Deserialize)]
struct PluginManifestInner {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub engine_version: String,
    #[serde(default)]
    pub dependencies: Vec<String>,
}

/// Parsed plugin manifest.
#[derive(Debug, Clone)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub engine_version: String,
    pub dependencies: Vec<String>,
    pub provides: PluginProvides,
}

impl PluginManifest {
    /// Parse a plugin.toml string into a PluginManifest.
    pub fn from_toml(toml_str: &str) -> Result<Self, String> {
        let parsed: PluginToml = toml::from_str(toml_str)
            .map_err(|e| format!("Failed to parse plugin.toml: {e}"))?;
        Ok(Self {
            name: parsed.plugin.name,
            version: parsed.plugin.version,
            author: parsed.plugin.author,
            description: parsed.plugin.description,
            engine_version: parsed.plugin.engine_version,
            dependencies: parsed.plugin.dependencies,
            provides: parsed.provides,
        })
    }

    /// Check whether this plugin is compatible with the given engine version.
    /// Uses simple major.minor matching: "0.1.x" matches any "0.1.*" engine version.
    /// The engine_version field uses "x" as a wildcard for the patch component.
    pub fn is_compatible(&self, engine_version: &str) -> bool {
        let manifest_parts: Vec<&str> = self.engine_version.split('.').collect();
        let engine_parts: Vec<&str> = engine_version.split('.').collect();

        if manifest_parts.len() < 2 || engine_parts.len() < 2 {
            return false;
        }

        // Major must match exactly
        if manifest_parts[0] != engine_parts[0] {
            return false;
        }

        // Minor must match exactly
        if manifest_parts[1] != engine_parts[1] {
            return false;
        }

        // Patch: if manifest uses "x", any patch matches. Otherwise exact match.
        if manifest_parts.len() >= 3 && engine_parts.len() >= 3 {
            if manifest_parts[2] != "x" && manifest_parts[2] != engine_parts[2] {
                return false;
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_MANIFEST: &str = r#"
[plugin]
name = "my_ui_kit"
version = "0.2.0"
author = "Someone"
description = "Custom UI components"
engine_version = "0.1.x"
dependencies = []

[provides]
scripts = ["scripts/ui_helpers.py"]
rooms = ["data/rooms/"]
items = ["data/items/"]
"#;

    #[test]
    fn parse_valid_manifest() {
        let manifest = PluginManifest::from_toml(SAMPLE_MANIFEST).unwrap();
        assert_eq!(manifest.name, "my_ui_kit");
        assert_eq!(manifest.version, "0.2.0");
        assert_eq!(manifest.author, Some("Someone".to_string()));
        assert_eq!(manifest.description, Some("Custom UI components".to_string()));
        assert_eq!(manifest.engine_version, "0.1.x");
        assert!(manifest.dependencies.is_empty());
        assert_eq!(manifest.provides.scripts, vec!["scripts/ui_helpers.py"]);
        assert_eq!(manifest.provides.rooms, vec!["data/rooms/"]);
        assert_eq!(manifest.provides.items, vec!["data/items/"]);
        assert!(manifest.provides.dialogs.is_empty());
    }

    #[test]
    fn parse_manifest_with_missing_optional_fields() {
        let toml_str = r#"
[plugin]
name = "minimal_plugin"
version = "1.0.0"
"#;
        let manifest = PluginManifest::from_toml(toml_str).unwrap();
        assert_eq!(manifest.name, "minimal_plugin");
        assert_eq!(manifest.author, None);
        assert_eq!(manifest.description, None);
        assert!(manifest.dependencies.is_empty());
        assert!(manifest.provides.scripts.is_empty());
    }

    #[test]
    fn version_compatible_with_wildcard() {
        let manifest = PluginManifest::from_toml(SAMPLE_MANIFEST).unwrap();
        assert!(manifest.is_compatible("0.1.0"));
        assert!(manifest.is_compatible("0.1.5"));
        assert!(manifest.is_compatible("0.1.99"));
    }

    #[test]
    fn version_incompatible_major() {
        let manifest = PluginManifest::from_toml(SAMPLE_MANIFEST).unwrap();
        assert!(!manifest.is_compatible("1.1.0"));
    }

    #[test]
    fn version_incompatible_minor() {
        let manifest = PluginManifest::from_toml(SAMPLE_MANIFEST).unwrap();
        assert!(!manifest.is_compatible("0.2.0"));
    }

    #[test]
    fn version_exact_match() {
        let toml_str = r#"
[plugin]
name = "exact"
version = "1.0.0"
engine_version = "0.1.0"
"#;
        let manifest = PluginManifest::from_toml(toml_str).unwrap();
        assert!(manifest.is_compatible("0.1.0"));
        assert!(!manifest.is_compatible("0.1.1"));
    }

    #[test]
    fn parse_manifest_with_dependencies() {
        let toml_str = r#"
[plugin]
name = "dependent"
version = "0.1.0"
engine_version = "0.1.x"
dependencies = ["base_plugin", "ui_kit"]
"#;
        let manifest = PluginManifest::from_toml(toml_str).unwrap();
        assert_eq!(manifest.dependencies, vec!["base_plugin", "ui_kit"]);
    }

    #[test]
    fn invalid_toml_returns_error() {
        let result = PluginManifest::from_toml("not valid toml {{{}}}");
        assert!(result.is_err());
    }
}
