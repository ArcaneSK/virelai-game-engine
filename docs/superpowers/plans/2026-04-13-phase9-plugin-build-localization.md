# Phase 9: Plugin System, Build Pipeline & Localization — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add plugin packages (scripts + data bundles), build/packaging pipeline (.vpak archives), and localization (string tables with opt-in text_key).

**Architecture:** New virelai_plugin crate for plugin discovery and loading. VpakWriter/VpakReader in virelai_asset for archive format. StringTable in virelai_project for locale lookup. CLI gains Build and Pack subcommands. Dialog nodes gain text_key for localized text. Plugin data/scripts merge into existing AssetCatalog and ScriptRuntime.

**Tech Stack:** Rust 2021, `zstd` (compression, already in workspace), `serde_json` (vpak manifest, already in workspace), existing TOML/RON parsers.

---

## File Structure

```
crates/
  virelai_plugin/
    Cargo.toml
    src/
      lib.rs
      manifest.rs          # PluginManifest, TOML parsing, version checking
      registry.rs          # PluginRegistry, LoadedPlugin, dependency resolution
      loader.rs            # discover_plugins(), load_all()
    tests/
      manifest_test.rs
      registry_test.rs
  virelai_asset/src/
    catalog.rs             # Add Plugin, LocaleTable to AssetType; extend ScanDirs
    vpak.rs                # NEW: VpakWriter, VpakReader, VpakEntry
  virelai_project/src/
    config.rs              # Add LocalizationConfig, PluginsConfig
    context.rs             # Add plugins_dir(), locales_dir()
    settings.rs            # Add locale to PlayerSettings
    string_table.rs        # NEW: StringTable loading and lookup
  virelai_dialog/src/
    dialog.rs              # Add text_key to DialogNode and DialogChoice
  virelai_core/src/
    events.rs              # Add PluginLoaded, PluginError
src/
  main.rs                  # Add Build/Pack commands, plugin loading, locale loading, vpak support
test_project/
  plugins/
    example_plugin/
      plugin.toml
      scripts/example_plugin.py
      data/rooms/
      data/dialogs/
      data/items/
  locales/
    en.toml
    fr.toml
```

---

### Task 1: Crate Setup & Dependencies

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Create: `crates/virelai_plugin/Cargo.toml`
- Create: `crates/virelai_plugin/src/lib.rs`
- Create: `crates/virelai_plugin/src/manifest.rs`
- Create: `crates/virelai_plugin/src/registry.rs`
- Create: `crates/virelai_plugin/src/loader.rs`

- [ ] **Step 1: Add virelai_plugin to workspace members and dependencies**

Add to root `Cargo.toml`:
```toml
# [workspace] members -- add after "crates/virelai_script":
"crates/virelai_plugin",

# [workspace.dependencies] -- add:
virelai_plugin = { path = "crates/virelai_plugin" }

# Root binary [dependencies] -- add:
virelai_plugin = { workspace = true }
```

The full `[workspace]` members should be:
```toml
[workspace]
resolver = "2"
members = [
    "crates/virelai_core",
    "crates/virelai_render",
    "crates/virelai_input",
    "crates/virelai_anim",
    "crates/virelai_scene",
    "crates/virelai_audio",
    "crates/virelai_dialog",
    "crates/virelai_inventory",
    "crates/virelai_project",
    "crates/virelai_asset",
    "crates/virelai_ai",
    "crates/virelai_debug",
    "crates/virelai_editor",
    "crates/virelai_editor_bin",
    "crates/virelai_script",
    "crates/virelai_plugin",
]
```

Also add `zstd` and `serde_json` to the `virelai_asset` dependencies (for vpak, Task 9):
```toml
# crates/virelai_asset/Cargo.toml [dependencies] -- add:
zstd.workspace = true
serde_json.workspace = true
serde.workspace = true
```

- [ ] **Step 2: Create virelai_plugin crate**

```toml
# crates/virelai_plugin/Cargo.toml
[package]
name = "virelai_plugin"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
serde.workspace = true
toml.workspace = true
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

- [ ] **Step 3: Create stub module files**

```rust
// crates/virelai_plugin/src/lib.rs
pub mod manifest;
pub mod registry;
pub mod loader;
```

Create each stub file with minimal content to compile:
```rust
// crates/virelai_plugin/src/manifest.rs
// PluginManifest, TOML parsing, version check -- implemented in Task 7
```

```rust
// crates/virelai_plugin/src/registry.rs
// PluginRegistry, LoadedPlugin, dependency resolution -- implemented in Task 8
```

```rust
// crates/virelai_plugin/src/loader.rs
// Plugin discovery and loading -- implemented in Task 8
```

- [ ] **Step 4: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles cleanly with the new empty crate.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml crates/virelai_plugin/ crates/virelai_asset/Cargo.toml
git commit -m "feat: scaffold virelai_plugin crate with stub modules"
```

---

### Task 2: Extended Events (virelai_core)

**Files:**
- Modify: `crates/virelai_core/src/events.rs`

- [ ] **Step 1: Add PluginLoaded and PluginError to EngineEvent**

In `crates/virelai_core/src/events.rs`, add two new variants to the `EngineEvent` enum after `RoomExited`:

```rust
/// A plugin was successfully loaded.
PluginLoaded { name: String, version: String },
/// A plugin failed to load.
PluginError { name: String, reason: String },
```

The updated enum should include (showing only new variants at the end):
```rust
pub enum EngineEvent {
    // ... existing variants through RoomExited ...
    /// A plugin was successfully loaded.
    PluginLoaded { name: String, version: String },
    /// A plugin failed to load.
    PluginError { name: String, reason: String },
}
```

- [ ] **Step 2: Verify compilation**

Run: `cargo check -p virelai_core`
Expected: compiles cleanly. Existing match arms on EngineEvent do not need updating because they use wildcard patterns or specific matches. If any match arms are exhaustive without wildcards, add the new variants.

**NOTE:** Check `src/main.rs` and `crates/virelai_script/` for any exhaustive match on EngineEvent. If found, add `EngineEvent::PluginLoaded { .. } => {}` and `EngineEvent::PluginError { .. } => {}` arms.

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_core/src/events.rs
git commit -m "feat: add PluginLoaded and PluginError engine events"
```

---

### Task 3: Config & Path Extensions (virelai_project)

**Files:**
- Modify: `crates/virelai_project/src/config.rs`
- Modify: `crates/virelai_project/src/context.rs`
- Modify: `crates/virelai_project/src/settings.rs`

- [ ] **Step 1: Add LocalizationConfig and PluginsConfig to config.rs**

Add after the `AIConfig` struct (and its impl):

```rust
/// Localization configuration -- which locales the project supports.
#[derive(Debug, Clone, Deserialize)]
pub struct LocalizationConfig {
    #[serde(default = "default_locale")]
    pub default_locale: String,
    #[serde(default = "default_supported_locales")]
    pub supported_locales: Vec<String>,
}

fn default_locale() -> String { "en".to_string() }
fn default_supported_locales() -> Vec<String> { vec!["en".to_string()] }

impl Default for LocalizationConfig {
    fn default() -> Self {
        Self {
            default_locale: default_locale(),
            supported_locales: default_supported_locales(),
        }
    }
}

/// Plugin system configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct PluginsConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub strict_versions: bool,
}

fn default_true() -> bool { true }

impl Default for PluginsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            strict_versions: false,
        }
    }
}
```

- [ ] **Step 2: Add fields to ProjectConfig**

Add to the `ProjectConfig` struct:
```rust
pub struct ProjectConfig {
    // ... existing fields ...
    #[serde(default)]
    pub localization: LocalizationConfig,
    #[serde(default)]
    pub plugins: PluginsConfig,
}
```

- [ ] **Step 3: Add plugins and locales to PathsConfig**

Add two new fields to `PathsConfig`:
```rust
pub struct PathsConfig {
    // ... existing 7 fields ...
    #[serde(default = "default_plugins_path")]
    pub plugins: String,
    #[serde(default = "default_locales_path")]
    pub locales: String,
}
```

Add default functions:
```rust
fn default_plugins_path() -> String { "plugins".to_string() }
fn default_locales_path() -> String { "locales".to_string() }
```

Update the `Default` impl for `PathsConfig`:
```rust
impl Default for PathsConfig {
    fn default() -> Self {
        Self {
            rooms: default_rooms_path(),
            dialogs: default_dialogs_path(),
            items: default_items_path(),
            art: default_art_path(),
            audio: default_audio_path(),
            saves: default_saves_path(),
            scripts: default_scripts_path(),
            plugins: default_plugins_path(),
            locales: default_locales_path(),
        }
    }
}
```

- [ ] **Step 4: Add plugins_dir() and locales_dir() to ProjectContext**

In `crates/virelai_project/src/context.rs`, add to the `impl ProjectContext` block:

```rust
pub fn plugins_dir(&self) -> PathBuf {
    self.root.join(&self.config.paths.plugins)
}

pub fn locales_dir(&self) -> PathBuf {
    self.root.join(&self.config.paths.locales)
}

pub fn localization_config(&self) -> &crate::config::LocalizationConfig {
    &self.config.localization
}

pub fn plugins_config(&self) -> &crate::config::PluginsConfig {
    &self.config.plugins
}
```

Update the import at the top of `context.rs` to include the new types:
```rust
use crate::config::{
    AIConfig, ProjectConfig, DisplayConfig, AudioConfig,
    MenuTheme, CustomSettingDef, BuildConfig, LocalizationConfig, PluginsConfig,
};
```

- [ ] **Step 5: Add locale to PlayerSettings**

In `crates/virelai_project/src/settings.rs`, add a `locale` field to `PlayerSettings`:

```rust
pub struct PlayerSettings {
    #[serde(default)]
    pub display: PlayerDisplaySettings,
    #[serde(default)]
    pub audio: PlayerAudioSettings,
    #[serde(default)]
    pub custom: HashMap<String, SettingValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
}
```

This is backward compatible -- existing settings.toml files without `locale` deserialize to `None`.

- [ ] **Step 6: Update test for new ProjectConfig fields**

In `context.rs` tests, update the `ProjectConfig` construction to include the new fields:
```rust
let config = ProjectConfig {
    project: ProjectInfo { ... },
    paths: PathsConfig::default(),
    display: DisplayConfig::default(),
    audio: AudioConfig::default(),
    menu_theme: MenuTheme::default(),
    custom_settings: Vec::new(),
    build: BuildConfig::default(),
    ai: AIConfig::default(),
    localization: LocalizationConfig::default(),
    plugins: PluginsConfig::default(),
};
```

Add assertions for the new paths:
```rust
assert_eq!(ctx.plugins_dir(), root.join("plugins"));
assert_eq!(ctx.locales_dir(), root.join("locales"));
```

- [ ] **Step 7: Verify compilation and run tests**

Run: `cargo test -p virelai_project`
Expected: all tests pass, including the updated path resolution test.

- [ ] **Step 8: Commit**

```bash
git add crates/virelai_project/src/
git commit -m "feat: add localization, plugins config and path accessors"
```

---

### Task 4: ScanDirs Extension (virelai_asset)

**Files:**
- Modify: `crates/virelai_asset/src/catalog.rs`
- Modify: `src/main.rs` (ScanDirs construction call sites)

- [ ] **Step 1: Add Plugin and LocaleTable to AssetType**

In `crates/virelai_asset/src/catalog.rs`, extend the `AssetType` enum:

```rust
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
```

- [ ] **Step 2: Add plugins and locales to ScanDirs**

```rust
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
```

- [ ] **Step 3: Update scan() and rescan() to include new directories**

Add scanning for plugin.toml files in plugins/ and .toml files in locales/:

```rust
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
```

Update `rescan()` to clear and re-scan all directories including the two new ones:

```rust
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
```

- [ ] **Step 4: Add scan_plugin_manifests() helper**

This scans `plugins/*/plugin.toml` to discover plugin manifests:

```rust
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
```

- [ ] **Step 5: Update ALL ScanDirs construction call sites in main.rs**

Search `src/main.rs` for every place `ScanDirs {` is constructed. Add the two new fields:
```rust
plugins: ctx.plugins_dir(),
locales: ctx.locales_dir(),
```

There are typically two call sites: one in `run_game()` and one in the editor path. Update both.

Also update any `ScanDirs` construction in `crates/virelai_editor_bin/src/main.rs` if present.

- [ ] **Step 6: Write tests**

Add a test in `crates/virelai_asset/tests/` (or inline in catalog.rs) that creates a temp directory with a `plugins/test_plugin/plugin.toml` and `locales/en.toml`, scans, and verifies the entries are found with the correct AssetType.

- [ ] **Step 7: Verify compilation and run tests**

Run: `cargo test --workspace`
Expected: all tests pass.

- [ ] **Step 8: Commit**

```bash
git add crates/virelai_asset/src/catalog.rs src/main.rs
git commit -m "feat: add Plugin and LocaleTable asset types, extend ScanDirs"
```

---

### Task 5: Dialog text_key Extension (virelai_dialog)

**Files:**
- Modify: `crates/virelai_dialog/src/dialog.rs`

- [ ] **Step 1: Add text_key to DialogNode**

Add the field after the existing `enabled` field:
```rust
pub struct DialogNode {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: NodeType,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub choices: Vec<DialogChoice>,
    #[serde(default)]
    pub next: Option<String>,
    #[serde(default)]
    pub sets: Vec<String>,
    #[serde(default)]
    pub fallback: Option<String>,
    #[serde(default)]
    pub constraints: Option<String>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Localization key for looking up translated text in a StringTable.
    /// When set, the engine looks up this key first; falls back to inline `text`.
    #[serde(default)]
    pub text_key: Option<String>,
}
```

- [ ] **Step 2: Add text_key to DialogChoice**

```rust
pub struct DialogChoice {
    pub text: String,
    pub next: String,
    #[serde(default)]
    pub requires: Vec<String>,
    /// Localization key for looking up translated choice text.
    /// Falls back to inline `text` if missing or no translation found.
    #[serde(default)]
    pub text_key: Option<String>,
}
```

- [ ] **Step 3: Verify backward compatibility**

Existing dialog TOML files that do not include `text_key` should parse without error because the field uses `#[serde(default)]`. Run the existing dialog tests.

- [ ] **Step 4: Write tests**

Add to a test module in `dialog.rs` or `crates/virelai_dialog/tests/`:

```rust
#[test]
fn parse_dialog_node_with_text_key() {
    let toml_str = r#"
[meta]
character_id = "innkeeper"

[[nodes]]
id = "greeting"
type = "say"
text = "Welcome!"
text_key = "dialog.innkeeper.greeting"
next = "farewell"

[[nodes]]
id = "farewell"
type = "say"
text = "Goodbye."
"#;
    let dialog = DialogFile::from_toml(toml_str).unwrap();
    assert_eq!(dialog.nodes[0].text_key, Some("dialog.innkeeper.greeting".to_string()));
    assert_eq!(dialog.nodes[1].text_key, None);
}

#[test]
fn parse_dialog_choice_with_text_key() {
    let toml_str = r#"
[meta]
character_id = "innkeeper"

[[nodes]]
id = "ask"
type = "choice"
text = "What would you like?"

[[nodes.choices]]
text = "A room"
text_key = "dialog.innkeeper.choice_room"
next = "room"

[[nodes.choices]]
text = "A drink"
next = "drink"
"#;
    let dialog = DialogFile::from_toml(toml_str).unwrap();
    let choices = &dialog.nodes[0].choices;
    assert_eq!(choices[0].text_key, Some("dialog.innkeeper.choice_room".to_string()));
    assert_eq!(choices[1].text_key, None);
}
```

- [ ] **Step 5: Run tests**

Run: `cargo test -p virelai_dialog`
Expected: all tests pass.

- [ ] **Step 6: Commit**

```bash
git add crates/virelai_dialog/src/dialog.rs
git commit -m "feat: add text_key field to DialogNode and DialogChoice for localization"
```

---

### Task 6: StringTable (TDD) — virelai_project

**Files:**
- Create: `crates/virelai_project/src/string_table.rs`
- Modify: `crates/virelai_project/src/lib.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_project/src/string_table.rs` with the test module:

```rust
use std::collections::HashMap;
use std::path::Path;

/// A string table for a single locale, loaded from a TOML file.
/// Nested TOML tables are flattened to dotted keys:
///   [dialog.innkeeper] greeting = "Hello" -> "dialog.innkeeper.greeting" = "Hello"
pub struct StringTable {
    locale: String,
    entries: HashMap<String, String>,
}

impl StringTable {
    /// Load a string table from `<locale_dir>/<locale_name>.toml`.
    pub fn load(locale_dir: &Path, locale_name: &str) -> Result<Self, String> {
        let path = locale_dir.join(format!("{locale_name}.toml"));
        let contents = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        Self::from_toml_str(locale_name, &contents)
    }

    /// Load from raw bytes (for vpak loading).
    pub fn load_from_bytes(locale_name: &str, data: &[u8]) -> Result<Self, String> {
        let contents = std::str::from_utf8(data)
            .map_err(|e| format!("Invalid UTF-8 in locale {locale_name}: {e}"))?;
        Self::from_toml_str(locale_name, contents)
    }

    /// Parse a TOML string into a StringTable, flattening nested tables to dotted keys.
    fn from_toml_str(locale_name: &str, toml_str: &str) -> Result<Self, String> {
        let value: toml::Value = toml::from_str(toml_str)
            .map_err(|e| format!("Failed to parse locale {locale_name}: {e}"))?;
        let mut entries = HashMap::new();
        Self::flatten(&value, "", &mut entries);
        Ok(Self {
            locale: locale_name.to_string(),
            entries,
        })
    }

    /// Recursively flatten a TOML Value tree into dotted-key string entries.
    fn flatten(value: &toml::Value, prefix: &str, entries: &mut HashMap<String, String>) {
        match value {
            toml::Value::Table(table) => {
                for (key, val) in table {
                    let full_key = if prefix.is_empty() {
                        key.clone()
                    } else {
                        format!("{prefix}.{key}")
                    };
                    Self::flatten(val, &full_key, entries);
                }
            }
            toml::Value::String(s) => {
                entries.insert(prefix.to_string(), s.clone());
            }
            // Non-string leaf values are ignored (localization is strings only)
            _ => {}
        }
    }

    /// Look up a translation by dotted key.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(|s| s.as_str())
    }

    /// Look up a translation, returning fallback if not found.
    pub fn get_or<'a>(&'a self, key: &str, fallback: &'a str) -> &'a str {
        self.entries.get(key).map(|s| s.as_str()).unwrap_or(fallback)
    }

    /// Iterate over all keys in the string table.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(|s| s.as_str())
    }

    /// Which locale this table is for.
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// Number of entries in the table.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the table is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const SAMPLE_TOML: &str = r#"
[dialog.innkeeper]
greeting = "Welcome to the tavern, stranger!"
farewell = "Safe travels!"

[item]
rusty_key.name = "Rusty Key"
rusty_key.description = "An old, rusty key."

[ui]
inventory = "Inventory"
save = "Save"
"#;

    #[test]
    fn load_from_toml_string() {
        let table = StringTable::from_toml_str("en", SAMPLE_TOML).unwrap();
        assert_eq!(table.locale(), "en");
        assert_eq!(table.len(), 6);
    }

    #[test]
    fn get_existing_key() {
        let table = StringTable::from_toml_str("en", SAMPLE_TOML).unwrap();
        assert_eq!(table.get("dialog.innkeeper.greeting"), Some("Welcome to the tavern, stranger!"));
        assert_eq!(table.get("ui.save"), Some("Save"));
    }

    #[test]
    fn get_missing_key_returns_none() {
        let table = StringTable::from_toml_str("en", SAMPLE_TOML).unwrap();
        assert_eq!(table.get("dialog.innkeeper.nonexistent"), None);
    }

    #[test]
    fn get_or_with_fallback() {
        let table = StringTable::from_toml_str("en", SAMPLE_TOML).unwrap();
        assert_eq!(table.get_or("ui.inventory", "default"), "Inventory");
        assert_eq!(table.get_or("ui.missing", "default"), "default");
    }

    #[test]
    fn load_from_bytes() {
        let data = SAMPLE_TOML.as_bytes();
        let table = StringTable::load_from_bytes("en", data).unwrap();
        assert_eq!(table.get("dialog.innkeeper.farewell"), Some("Safe travels!"));
    }

    #[test]
    fn keys_returns_all_keys() {
        let table = StringTable::from_toml_str("en", SAMPLE_TOML).unwrap();
        let mut keys: Vec<&str> = table.keys().collect();
        keys.sort();
        assert_eq!(keys, vec![
            "dialog.innkeeper.farewell",
            "dialog.innkeeper.greeting",
            "item.rusty_key.description",
            "item.rusty_key.name",
            "ui.inventory",
            "ui.save",
        ]);
    }

    #[test]
    fn load_from_file() {
        let dir = std::env::temp_dir().join("virelai_string_table_test");
        let _ = fs::create_dir_all(&dir);
        fs::write(dir.join("fr.toml"), r#"
[ui]
inventory = "Inventaire"
save = "Sauvegarder"
"#).unwrap();
        let table = StringTable::load(&dir, "fr").unwrap();
        assert_eq!(table.locale(), "fr");
        assert_eq!(table.get("ui.inventory"), Some("Inventaire"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nested_dotted_keys_flattened_correctly() {
        let toml_str = r#"
[a.b]
c = "value1"
[a]
d = "value2"
"#;
        let table = StringTable::from_toml_str("test", toml_str).unwrap();
        assert_eq!(table.get("a.b.c"), Some("value1"));
        assert_eq!(table.get("a.d"), Some("value2"));
    }
}
```

- [ ] **Step 2: Add module to lib.rs**

In `crates/virelai_project/src/lib.rs`, add:
```rust
pub mod string_table;
```

- [ ] **Step 3: Verify tests pass**

Run: `cargo test -p virelai_project`
Expected: all StringTable tests pass.

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_project/src/string_table.rs crates/virelai_project/src/lib.rs
git commit -m "feat: add StringTable with TOML flattening and locale lookup (TDD)"
```

---

### Task 7: PluginManifest (TDD) — virelai_plugin

**Files:**
- Modify: `crates/virelai_plugin/src/manifest.rs`

- [ ] **Step 1: Write the PluginManifest struct and parser**

Replace the stub in `crates/virelai_plugin/src/manifest.rs`:

```rust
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
```

- [ ] **Step 2: Run tests**

Run: `cargo test -p virelai_plugin`
Expected: all manifest tests pass.

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_plugin/src/manifest.rs
git commit -m "feat: add PluginManifest with TOML parsing and version compatibility (TDD)"
```

---

### Task 8: PluginRegistry (TDD) — virelai_plugin

**Files:**
- Modify: `crates/virelai_plugin/src/registry.rs`
- Modify: `crates/virelai_plugin/src/loader.rs`

- [ ] **Step 1: Write PluginRegistry and LoadedPlugin**

Replace the stub in `crates/virelai_plugin/src/registry.rs`:

```rust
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
```

- [ ] **Step 2: Write the plugin discovery function in loader.rs**

Replace the stub in `crates/virelai_plugin/src/loader.rs`:

```rust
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
```

- [ ] **Step 3: Write tests**

Create `crates/virelai_plugin/tests/registry_test.rs`:

```rust
use std::fs;
use std::path::PathBuf;
use virelai_plugin::registry::PluginRegistry;

fn create_test_plugins(base: &std::path::Path) {
    // Plugin A: no dependencies
    let a_dir = base.join("plugin_a");
    fs::create_dir_all(&a_dir).unwrap();
    fs::write(a_dir.join("plugin.toml"), r#"
[plugin]
name = "plugin_a"
version = "1.0.0"
engine_version = "0.1.x"
dependencies = []

[provides]
scripts = ["scripts/a.py"]
rooms = ["data/rooms/"]
"#).unwrap();

    // Plugin B: depends on A
    let b_dir = base.join("plugin_b");
    fs::create_dir_all(&b_dir).unwrap();
    fs::write(b_dir.join("plugin.toml"), r#"
[plugin]
name = "plugin_b"
version = "1.0.0"
engine_version = "0.1.x"
dependencies = ["plugin_a"]

[provides]
scripts = ["scripts/b.py"]
"#).unwrap();
}

#[test]
fn load_plugins_in_dependency_order() {
    let base = std::env::temp_dir().join("virelai_registry_test_order");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    create_test_plugins(&base);

    let (registry, errors) = PluginRegistry::load_all(&base, "0.1.0", false);
    assert!(errors.is_empty(), "Errors: {:?}", errors);
    assert_eq!(registry.count(), 2);

    // A should come before B (B depends on A)
    let names: Vec<&str> = registry.list().iter().map(|p| p.manifest.name.as_str()).collect();
    let a_pos = names.iter().position(|n| *n == "plugin_a").unwrap();
    let b_pos = names.iter().position(|n| *n == "plugin_b").unwrap();
    assert!(a_pos < b_pos, "plugin_a should load before plugin_b");

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn detect_circular_dependency() {
    let base = std::env::temp_dir().join("virelai_registry_test_cycle");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    let x_dir = base.join("plugin_x");
    fs::create_dir_all(&x_dir).unwrap();
    fs::write(x_dir.join("plugin.toml"), r#"
[plugin]
name = "plugin_x"
version = "1.0.0"
engine_version = "0.1.x"
dependencies = ["plugin_y"]
"#).unwrap();

    let y_dir = base.join("plugin_y");
    fs::create_dir_all(&y_dir).unwrap();
    fs::write(y_dir.join("plugin.toml"), r#"
[plugin]
name = "plugin_y"
version = "1.0.0"
engine_version = "0.1.x"
dependencies = ["plugin_x"]
"#).unwrap();

    let (registry, errors) = PluginRegistry::load_all(&base, "0.1.0", false);
    // Cycle participants are excluded from the result but non-cycle plugins are kept
    assert_eq!(registry.count(), 0); // both plugins are in the cycle
    assert!(!errors.is_empty());
    assert!(errors.iter().any(|e| e.contains("Circular")), "Expected cycle error, got: {:?}", errors);

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn script_paths_returns_absolute() {
    let base = std::env::temp_dir().join("virelai_registry_test_scripts");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    create_test_plugins(&base);

    let (registry, _) = PluginRegistry::load_all(&base, "0.1.0", false);
    let scripts = registry.script_paths();
    assert_eq!(scripts.len(), 2);
    // All paths should be absolute
    for path in &scripts {
        assert!(path.is_absolute(), "Expected absolute path: {}", path.display());
    }

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn get_by_name() {
    let base = std::env::temp_dir().join("virelai_registry_test_get");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    create_test_plugins(&base);

    let (registry, _) = PluginRegistry::load_all(&base, "0.1.0", false);
    assert!(registry.get("plugin_a").is_some());
    assert!(registry.get("plugin_b").is_some());
    assert!(registry.get("nonexistent").is_none());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn empty_plugins_dir() {
    let base = std::env::temp_dir().join("virelai_registry_test_empty");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    let (registry, errors) = PluginRegistry::load_all(&base, "0.1.0", false);
    assert_eq!(registry.count(), 0);
    assert!(errors.is_empty());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn nonexistent_plugins_dir() {
    let base = std::env::temp_dir().join("virelai_registry_test_missing");
    let _ = fs::remove_dir_all(&base);

    let (registry, errors) = PluginRegistry::load_all(&base, "0.1.0", false);
    assert_eq!(registry.count(), 0);
    assert!(errors.is_empty());

    // Don't clean up — it doesn't exist
}
```

- [ ] **Step 4: Run tests**

Run: `cargo test -p virelai_plugin`
Expected: all registry and manifest tests pass.

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_plugin/
git commit -m "feat: add PluginRegistry with dependency resolution and discovery (TDD)"
```

---

### Task 9: VpakWriter (TDD) — virelai_asset

**Files:**
- Create: `crates/virelai_asset/src/vpak.rs`
- Modify: `crates/virelai_asset/src/lib.rs`

- [ ] **Step 1: Write VpakEntry, VpakWriter, and header constants**

Create `crates/virelai_asset/src/vpak.rs`:

```rust
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// Magic bytes at the start of every .vpak file.
const VPAK_MAGIC: &[u8; 4] = b"VPAK";
/// Current format version.
const VPAK_VERSION: u32 = 1;
/// Header size: 4 (magic) + 4 (version) + 4 (entry count) + 8 (manifest offset) = 20 bytes.
const VPAK_HEADER_SIZE: u64 = 20;

/// A single entry in the vpak archive manifest.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct VpakEntry {
    /// Relative path within the archive (forward slashes).
    pub path: String,
    /// Byte offset of compressed data in the file.
    pub offset: u64,
    /// Uncompressed size in bytes.
    pub size: u64,
    /// Compressed size in bytes.
    pub compressed_size: u64,
}

/// Writes a .vpak archive file.
/// Usage: create with `new()`, call `add_file()` for each file, then `finish()`.
pub struct VpakWriter {
    writer: BufWriter<std::fs::File>,
    entries: Vec<VpakEntry>,
    current_offset: u64,
}

impl VpakWriter {
    /// Create a new VpakWriter that will write to the given path.
    /// Writes the header placeholder immediately (filled in by finish()).
    pub fn new(output_path: &Path) -> Result<Self, String> {
        let file = std::fs::File::create(output_path)
            .map_err(|e| format!("Failed to create {}: {e}", output_path.display()))?;
        let mut writer = BufWriter::new(file);

        // Write placeholder header (will be overwritten by finish())
        let header = [0u8; VPAK_HEADER_SIZE as usize];
        writer.write_all(&header)
            .map_err(|e| format!("Failed to write header: {e}"))?;

        Ok(Self {
            writer,
            entries: Vec::new(),
            current_offset: VPAK_HEADER_SIZE,
        })
    }

    /// Add a file to the archive. `relative_path` uses forward slashes.
    /// `data` is the uncompressed file content.
    pub fn add_file(&mut self, relative_path: &str, data: &[u8]) -> Result<(), String> {
        let compressed = zstd::encode_all(data, 3)
            .map_err(|e| format!("Failed to compress {relative_path}: {e}"))?;

        self.writer.write_all(&compressed)
            .map_err(|e| format!("Failed to write {relative_path}: {e}"))?;

        self.entries.push(VpakEntry {
            path: relative_path.to_string(),
            offset: self.current_offset,
            size: data.len() as u64,
            compressed_size: compressed.len() as u64,
        });

        self.current_offset += compressed.len() as u64;
        Ok(())
    }

    /// Finalize the archive: write the manifest, then update the header.
    pub fn finish(mut self) -> Result<(), String> {
        let manifest_offset = self.current_offset;
        let entry_count = self.entries.len() as u32;

        // Write zstd-compressed JSON manifest
        let manifest_json = serde_json::to_vec(&self.entries)
            .map_err(|e| format!("Failed to serialize manifest: {e}"))?;
        let compressed_manifest = zstd::encode_all(manifest_json.as_slice(), 3)
            .map_err(|e| format!("Failed to compress manifest: {e}"))?;
        self.writer.write_all(&compressed_manifest)
            .map_err(|e| format!("Failed to write manifest: {e}"))?;

        // Seek back to start and write the real header
        self.writer.seek(SeekFrom::Start(0))
            .map_err(|e| format!("Failed to seek to header: {e}"))?;
        self.writer.write_all(VPAK_MAGIC)
            .map_err(|e| format!("Failed to write magic: {e}"))?;
        self.writer.write_all(&VPAK_VERSION.to_le_bytes())
            .map_err(|e| format!("Failed to write version: {e}"))?;
        self.writer.write_all(&entry_count.to_le_bytes())
            .map_err(|e| format!("Failed to write entry count: {e}"))?;
        self.writer.write_all(&manifest_offset.to_le_bytes())
            .map_err(|e| format!("Failed to write manifest offset: {e}"))?;

        self.writer.flush()
            .map_err(|e| format!("Failed to flush: {e}"))?;
        Ok(())
    }
}
```

- [ ] **Step 2: Add module to lib.rs**

In `crates/virelai_asset/src/lib.rs`, add:
```rust
pub mod vpak;
```

- [ ] **Step 3: Write tests for VpakWriter**

Add at the bottom of `vpak.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn write_archive_with_entries() {
        let dir = std::env::temp_dir().join("virelai_vpak_writer_test");
        let _ = fs::create_dir_all(&dir);
        let vpak_path = dir.join("test.vpak");

        let mut writer = VpakWriter::new(&vpak_path).unwrap();
        writer.add_file("data/rooms/tavern.ron", b"Room(name: \"Tavern\")").unwrap();
        writer.add_file("dialogs/innkeeper.toml", b"[meta]\ncharacter_id = \"innkeeper\"").unwrap();
        writer.finish().unwrap();

        // Verify the file exists and has correct header
        let data = fs::read(&vpak_path).unwrap();
        assert!(data.len() > VPAK_HEADER_SIZE as usize);
        assert_eq!(&data[0..4], VPAK_MAGIC);
        let version = u32::from_le_bytes(data[4..8].try_into().unwrap());
        assert_eq!(version, 1);
        let entry_count = u32::from_le_bytes(data[8..12].try_into().unwrap());
        assert_eq!(entry_count, 2);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn empty_archive() {
        let dir = std::env::temp_dir().join("virelai_vpak_empty_test");
        let _ = fs::create_dir_all(&dir);
        let vpak_path = dir.join("empty.vpak");

        let writer = VpakWriter::new(&vpak_path).unwrap();
        writer.finish().unwrap();

        let data = fs::read(&vpak_path).unwrap();
        assert_eq!(&data[0..4], VPAK_MAGIC);
        let entry_count = u32::from_le_bytes(data[8..12].try_into().unwrap());
        assert_eq!(entry_count, 0);

        let _ = fs::remove_dir_all(&dir);
    }
}
```

- [ ] **Step 4: Run tests**

Run: `cargo test -p virelai_asset`
Expected: VpakWriter tests pass.

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_asset/src/vpak.rs crates/virelai_asset/src/lib.rs
git commit -m "feat: add VpakWriter with zstd compression and JSON manifest (TDD)"
```

---

### Task 10: VpakReader (TDD) — virelai_asset

**Files:**
- Modify: `crates/virelai_asset/src/vpak.rs`

- [ ] **Step 1: Add VpakReader implementation**

Add to `crates/virelai_asset/src/vpak.rs` after the VpakWriter impl:

```rust
/// Reads entries from a .vpak archive.
pub struct VpakReader {
    file: std::fs::File,
    entries: std::collections::HashMap<String, VpakEntry>,
}

impl VpakReader {
    /// Open a .vpak archive, reading the header and manifest.
    pub fn open(path: &Path) -> Result<Self, String> {
        let mut file = std::fs::File::open(path)
            .map_err(|e| format!("Failed to open {}: {e}", path.display()))?;

        // Read header (20 bytes)
        let mut header = [0u8; VPAK_HEADER_SIZE as usize];
        file.read_exact(&mut header)
            .map_err(|e| format!("Failed to read header: {e}"))?;

        // Validate magic
        if &header[0..4] != VPAK_MAGIC {
            return Err("Invalid .vpak file: bad magic".to_string());
        }

        let version = u32::from_le_bytes(header[4..8].try_into().unwrap());
        if version != VPAK_VERSION {
            return Err(format!("Unsupported .vpak version: {version}"));
        }

        let _entry_count = u32::from_le_bytes(header[8..12].try_into().unwrap());
        let manifest_offset = u64::from_le_bytes(header[12..20].try_into().unwrap());

        // Read manifest from manifest_offset to EOF
        file.seek(SeekFrom::Start(manifest_offset))
            .map_err(|e| format!("Failed to seek to manifest: {e}"))?;
        let mut compressed_manifest = Vec::new();
        file.read_to_end(&mut compressed_manifest)
            .map_err(|e| format!("Failed to read manifest: {e}"))?;

        let manifest_json = zstd::decode_all(compressed_manifest.as_slice())
            .map_err(|e| format!("Failed to decompress manifest: {e}"))?;
        let entries_vec: Vec<VpakEntry> = serde_json::from_slice(&manifest_json)
            .map_err(|e| format!("Failed to parse manifest: {e}"))?;

        let entries = entries_vec
            .into_iter()
            .map(|e| (e.path.clone(), e))
            .collect();

        Ok(Self { file, entries })
    }

    /// Read and decompress a single entry by relative path.
    pub fn read_entry(&mut self, relative_path: &str) -> Option<Vec<u8>> {
        let entry = self.entries.get(relative_path)?.clone();
        self.file.seek(SeekFrom::Start(entry.offset)).ok()?;
        let mut compressed = vec![0u8; entry.compressed_size as usize];
        self.file.read_exact(&mut compressed).ok()?;
        let decompressed = zstd::decode_all(compressed.as_slice()).ok()?;
        if decompressed.len() as u64 != entry.size {
            log::warn!(
                "Size mismatch for {}: expected {} got {}",
                relative_path, entry.size, decompressed.len()
            );
        }
        Some(decompressed)
    }

    /// List all entry paths in the archive.
    pub fn list_entries(&self) -> Vec<String> {
        let mut paths: Vec<String> = self.entries.keys().cloned().collect();
        paths.sort();
        paths
    }

    /// Check if an entry exists.
    pub fn contains(&self, relative_path: &str) -> bool {
        self.entries.contains_key(relative_path)
    }
}
```

- [ ] **Step 2: Write round-trip tests**

Add to the `#[cfg(test)] mod tests` in `vpak.rs`:

```rust
#[test]
fn round_trip_write_then_read() {
    let dir = std::env::temp_dir().join("virelai_vpak_roundtrip_test");
    let _ = fs::create_dir_all(&dir);
    let vpak_path = dir.join("roundtrip.vpak");

    // Write
    let mut writer = VpakWriter::new(&vpak_path).unwrap();
    writer.add_file("rooms/tavern.ron", b"Room(name: \"Tavern\")").unwrap();
    writer.add_file("dialogs/innkeeper.toml", b"[meta]\ncharacter_id = \"innkeeper\"").unwrap();
    writer.add_file("scripts/test.py", b"print('hello')").unwrap();
    writer.finish().unwrap();

    // Read
    let mut reader = VpakReader::open(&vpak_path).unwrap();

    // Verify contents
    let data = reader.read_entry("rooms/tavern.ron").unwrap();
    assert_eq!(data, b"Room(name: \"Tavern\")");

    let data = reader.read_entry("dialogs/innkeeper.toml").unwrap();
    assert_eq!(data, b"[meta]\ncharacter_id = \"innkeeper\"");

    let data = reader.read_entry("scripts/test.py").unwrap();
    assert_eq!(data, b"print('hello')");

    // Missing entry
    assert!(reader.read_entry("nonexistent").is_none());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn list_entries_sorted() {
    let dir = std::env::temp_dir().join("virelai_vpak_list_test");
    let _ = fs::create_dir_all(&dir);
    let vpak_path = dir.join("list.vpak");

    let mut writer = VpakWriter::new(&vpak_path).unwrap();
    writer.add_file("c.txt", b"c").unwrap();
    writer.add_file("a.txt", b"a").unwrap();
    writer.add_file("b.txt", b"b").unwrap();
    writer.finish().unwrap();

    let reader = VpakReader::open(&vpak_path).unwrap();
    assert_eq!(reader.list_entries(), vec!["a.txt", "b.txt", "c.txt"]);
    assert!(reader.contains("a.txt"));
    assert!(!reader.contains("d.txt"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn invalid_magic_returns_error() {
    let dir = std::env::temp_dir().join("virelai_vpak_bad_magic");
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("bad.vpak");
    fs::write(&path, b"NOT_VPAK_FILE_AT_ALL_NOPE").unwrap();

    let result = VpakReader::open(&path);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("bad magic"));

    let _ = fs::remove_dir_all(&dir);
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test -p virelai_asset`
Expected: all vpak tests pass (writer + reader + round-trip).

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_asset/src/vpak.rs
git commit -m "feat: add VpakReader with decompression and round-trip tests (TDD)"
```

---

### Task 11: from_bytes() Methods

**Files:**
- Modify: `crates/virelai_scene/src/room.rs`
- Modify: `crates/virelai_dialog/src/dialog.rs`
- Modify: `crates/virelai_inventory/src/item.rs`

- [ ] **Step 1: Add from_bytes() to RoomDef**

In `crates/virelai_scene/src/room.rs`, add to the `impl RoomDef` block:

```rust
/// Parse a RoomDef from raw bytes (RON format). Used for vpak loading.
pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
    let contents = std::str::from_utf8(data)
        .map_err(|e| format!("Invalid UTF-8 in room data: {e}"))?;
    Self::from_ron(contents)
}
```

- [ ] **Step 2: Add from_bytes() to DialogFile**

In `crates/virelai_dialog/src/dialog.rs`, add to the `impl DialogFile` block:

```rust
/// Parse a DialogFile from raw bytes (TOML format). Used for vpak loading.
pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
    let contents = std::str::from_utf8(data)
        .map_err(|e| format!("Invalid UTF-8 in dialog data: {e}"))?;
    Self::from_toml(contents)
}
```

- [ ] **Step 3: Add from_bytes() to ItemFile (or ItemDef)**

In `crates/virelai_inventory/src/item.rs`, add to the relevant impl block:

```rust
/// Parse from raw bytes (TOML format). Used for vpak loading.
pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
    let contents = std::str::from_utf8(data)
        .map_err(|e| format!("Invalid UTF-8 in item data: {e}"))?;
    Self::from_toml(contents)
}
```

**NOTE:** Check the exact type name in item.rs. The existing `from_toml()` is on whatever struct it's on (likely `ItemDef` or `ItemFile`). Add `from_bytes()` on the same struct.

- [ ] **Step 4: Write round-trip tests**

Add a test to each file verifying that `from_bytes(data)` produces the same result as parsing the string directly. For example in room.rs:

```rust
#[test]
fn from_bytes_round_trip() {
    let ron_str = "Room(name: \"TestRoom\", background: \"test.png\", hotspots: [], walk_areas: [])";
    let from_str = RoomDef::from_ron(ron_str).unwrap();
    let from_bytes = RoomDef::from_bytes(ron_str.as_bytes()).unwrap();
    assert_eq!(from_str.name, from_bytes.name);
}
```

- [ ] **Step 5: Run tests**

Run: `cargo test -p virelai_scene -p virelai_dialog -p virelai_inventory`
Expected: all tests pass.

- [ ] **Step 6: Commit**

```bash
git add crates/virelai_scene/src/room.rs crates/virelai_dialog/src/dialog.rs crates/virelai_inventory/src/item.rs
git commit -m "feat: add from_bytes() methods for vpak loading on RoomDef, DialogFile, ItemFile"
```

---

### Task 12: CLI Build & Pack Commands

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Add Build and Pack to the Commands enum**

```rust
#[derive(Subcommand)]
enum Commands {
    // ... existing Run, Editor ...

    /// Validate project structure and data integrity
    Check {
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
        /// Check a specific locale for missing/orphaned translation keys
        #[arg(long)]
        locale: Option<String>,
    },

    /// Build a distributable game package
    Build {
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
        /// Target platform (windows)
        #[arg(long, default_value = "windows")]
        target: String,
        /// Build in release mode
        #[arg(long)]
        release: bool,
    },
    /// Create a .vpak archive from project data
    Pack {
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
    },
}
```

- [ ] **Step 2: Wire up the new commands in main()**

In the `match` on `cli.command`, add arms:

```rust
Some(Commands::Check { project, locale }) => {
    run_check(project, locale);
}
Some(Commands::Build { project, target, release }) => {
    run_build(project, &target, release);
}
Some(Commands::Pack { project }) => {
    run_pack(project);
}
```

- [ ] **Step 3: Implement run_pack()**

```rust
fn run_pack(project_path: Option<String>) {
    // Resolve project context
    let project_toml = resolve_project_toml(project_path);
    let ctx = ProjectContext::load(&project_toml).expect("Failed to load project");

    // Scan asset catalog
    let scan_dirs = build_scan_dirs(&ctx);
    let catalog = AssetCatalog::scan(&scan_dirs);

    // Create output directory
    let output_dir = ctx.root().join("build");
    std::fs::create_dir_all(&output_dir).expect("Failed to create build directory");
    let vpak_path = output_dir.join("game.vpak");

    // Create vpak
    let mut writer = virelai_asset::vpak::VpakWriter::new(&vpak_path)
        .expect("Failed to create vpak writer");

    let mut file_count = 0u32;
    for entry in catalog.all_entries() {
        let data = match std::fs::read(&entry.path) {
            Ok(d) => d,
            Err(e) => {
                log::warn!("Skipping {}: {e}", entry.relative_path);
                continue;
            }
        };
        writer.add_file(&entry.relative_path, &data)
            .expect("Failed to add file to vpak");
        file_count += 1;
    }

    // Also pack project.toml
    let project_toml_data = std::fs::read(ctx.root().join("project.toml"))
        .expect("Failed to read project.toml");
    writer.add_file("project.toml", &project_toml_data).unwrap();
    file_count += 1;

    writer.finish().expect("Failed to finalize vpak");

    let vpak_size = std::fs::metadata(&vpak_path).map(|m| m.len()).unwrap_or(0);
    println!(
        "Packed {} files into {} ({:.1} MB)",
        file_count,
        vpak_path.display(),
        vpak_size as f64 / (1024.0 * 1024.0)
    );
}
```

**NOTE:** The `all_entries()` method does not exist on `AssetCatalog` yet. Add a simple public accessor:
```rust
// In catalog.rs:
pub fn all_entries(&self) -> &[AssetEntry] {
    &self.entries
}
```

- [ ] **Step 4: Implement run_build()**

```rust
fn run_build(project_path: Option<String>, target: &str, release: bool) {
    if target != "windows" {
        println!("Target '{target}' is not yet supported. Only 'windows' is available.");
        return;
    }

    // First, pack the data
    let project_toml = resolve_project_toml(project_path);
    let ctx = ProjectContext::load(&project_toml).expect("Failed to load project");

    let target_dir = ctx.root().join("build").join("windows");
    std::fs::create_dir_all(&target_dir).expect("Failed to create build directory");

    // Find engine binary
    // NOTE: The cargo `target/` directory lives at the workspace root (where
    // the top-level Cargo.toml is), not the project root (where project.toml
    // lives). Use current_dir() which should be the workspace root when
    // running `cargo run`.
    let profile = if release { "release" } else { "debug" };
    let binary_name = "virelai.exe";
    let binary_src = std::env::current_dir()
        .expect("Failed to determine current directory")
        .join("target")
        .join(profile)
        .join(binary_name);

    if !binary_src.is_file() {
        eprintln!(
            "Engine binary not found at {}. Run `cargo build {}` first.",
            binary_src.display(),
            if release { "--release" } else { "" }
        );
        std::process::exit(1);
    }

    // Copy binary
    let binary_dst = target_dir.join(binary_name);
    std::fs::copy(&binary_src, &binary_dst)
        .expect("Failed to copy engine binary");

    // Pack data
    let vpak_path = target_dir.join("game.vpak");
    let scan_dirs = build_scan_dirs(&ctx);
    let catalog = AssetCatalog::scan(&scan_dirs);

    let mut writer = virelai_asset::vpak::VpakWriter::new(&vpak_path)
        .expect("Failed to create vpak writer");

    let mut file_count = 0u32;
    let mut total_uncompressed = 0u64;
    for entry in catalog.all_entries() {
        let data = match std::fs::read(&entry.path) {
            Ok(d) => d,
            Err(e) => {
                log::warn!("Skipping {}: {e}", entry.relative_path);
                continue;
            }
        };
        total_uncompressed += data.len() as u64;
        writer.add_file(&entry.relative_path, &data).unwrap();
        file_count += 1;
    }

    // Pack project.toml
    let project_toml_data = std::fs::read(ctx.root().join("project.toml"))
        .expect("Failed to read project.toml");
    total_uncompressed += project_toml_data.len() as u64;
    writer.add_file("project.toml", &project_toml_data).unwrap();
    file_count += 1;

    writer.finish().unwrap();

    let vpak_size = std::fs::metadata(&vpak_path).map(|m| m.len()).unwrap_or(0);
    println!(
        "Built for {}: {} files, {:.1} MB -> {:.1} MB compressed",
        target,
        file_count,
        total_uncompressed as f64 / (1024.0 * 1024.0),
        vpak_size as f64 / (1024.0 * 1024.0)
    );
    println!("Output: {}", target_dir.display());
}
```

- [ ] **Step 5: Add helper functions**

Add `resolve_project_toml()` and `build_scan_dirs()` helpers (or extract from existing code if they already exist in different form):

```rust
fn resolve_project_toml(project_path: Option<String>) -> std::path::PathBuf {
    if let Some(p) = project_path {
        std::path::PathBuf::from(p)
    } else {
        discover_project_toml(&std::env::current_dir().unwrap())
            .expect("No project.toml found")
    }
}

fn build_scan_dirs(ctx: &ProjectContext) -> ScanDirs {
    ScanDirs {
        project_root: ctx.root().to_path_buf(),
        rooms: ctx.rooms_dir(),
        dialogs: ctx.dialogs_dir(),
        items: ctx.items_dir(),
        art: ctx.art_dir(),
        audio: ctx.audio_dir(),
        scripts: ctx.scripts_dir(),
        plugins: ctx.plugins_dir(),
        locales: ctx.locales_dir(),
    }
}
```

**NOTE:** If `resolve_project_toml()` or `build_scan_dirs()` already exist (perhaps from refactoring in earlier phases), reuse them. Otherwise create them and refactor existing duplicate code to use them.

- [ ] **Step 6: Verify compilation**

Run: `cargo check`
Expected: compiles. The Build and Pack commands are wired up.

- [ ] **Step 7: Commit**

```bash
git add src/main.rs crates/virelai_asset/src/catalog.rs
git commit -m "feat: add CLI Build and Pack commands with vpak packaging"
```

---

### Task 13: Test Plugin & Locale Data

**Files:**
- Create: `test_project/plugins/example_plugin/plugin.toml`
- Create: `test_project/plugins/example_plugin/scripts/example_plugin.py`
- Create: `test_project/locales/en.toml`
- Create: `test_project/locales/fr.toml`
- Modify: `test_project/project.toml`

- [ ] **Step 1: Create example plugin**

```toml
# test_project/plugins/example_plugin/plugin.toml
[plugin]
name = "example_plugin"
version = "0.1.0"
author = "Virelai Team"
description = "Example plugin demonstrating the plugin system"
engine_version = "0.1.x"
dependencies = []

[provides]
scripts = ["scripts/example_plugin.py"]
```

```python
# test_project/plugins/example_plugin/scripts/example_plugin.py
"""Example plugin script demonstrating the plugin system."""

from virelai import on_event, engine

@on_event("PluginLoaded")
def on_plugin_loaded(event):
    """Called when any plugin is loaded."""
    engine.log(f"Plugin loaded: {event.name} v{event.version}")
```

- [ ] **Step 2: Create locale files**

```toml
# test_project/locales/en.toml
[dialog.innkeeper]
greeting = "Welcome to the tavern, stranger!"
farewell = "Safe travels!"

[item]
rusty_key.name = "Rusty Key"
rusty_key.description = "An old, rusty key. Wonder what it opens?"

[ui]
inventory = "Inventory"
save = "Save"
load = "Load"
quit = "Quit"
look = "Look"
take = "Take"
use_verb = "Use"
talk = "Talk"
```

```toml
# test_project/locales/fr.toml
[dialog.innkeeper]
greeting = "Bienvenue a la taverne, etranger!"
farewell = "Bon voyage!"

[item]
rusty_key.name = "Cle Rouillee"
rusty_key.description = "Une vieille cle rouillee. Que peut-elle ouvrir?"

[ui]
inventory = "Inventaire"
save = "Sauvegarder"
load = "Charger"
quit = "Quitter"
look = "Regarder"
take = "Prendre"
use_verb = "Utiliser"
talk = "Parler"
```

- [ ] **Step 3: Update project.toml**

Add to `test_project/project.toml`:

```toml
[localization]
default_locale = "en"
supported_locales = ["en", "fr"]

[plugins]
enabled = true
strict_versions = false
```

- [ ] **Step 4: Verify the test project parses**

Run a quick check that the project.toml still loads:
```bash
cargo run -- check --project test_project/project.toml
```
Expected: no errors related to the new sections (they use serde defaults if not recognized by `check` yet).

- [ ] **Step 5: Commit**

```bash
git add test_project/
git commit -m "feat: add example plugin and locale files for testing"
```

---

### Task 14: Plugin Loading in Game Loop

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Add virelai_plugin import**

At the top of `src/main.rs`, add:
```rust
use virelai_plugin::registry::PluginRegistry;
```

- [ ] **Step 2: Load plugins after asset catalog scan**

In `run_game()`, after the initial `AssetCatalog::scan(...)`, add plugin loading:

```rust
// Load plugins
let (plugin_registry, plugin_errors) = if ctx.plugins_config().enabled {
    PluginRegistry::load_all(
        &ctx.plugins_dir(),
        ctx.project_version(),
        ctx.plugins_config().strict_versions,
    )
} else {
    (PluginRegistry::new(), Vec::new())
};

// Emit plugin events
for error in &plugin_errors {
    log::warn!("Plugin error: {error}");
    event_bus.emit(EngineEvent::PluginError {
        name: "unknown".to_string(),
        reason: error.clone(),
    });
}
for plugin in plugin_registry.list() {
    event_bus.emit(EngineEvent::PluginLoaded {
        name: plugin.manifest.name.clone(),
        version: plugin.manifest.version.clone(),
    });
}
```

- [ ] **Step 3: Register plugin scripts with ScriptRuntime**

After the existing script loading code, add plugin scripts:

```rust
// Load plugin scripts into the script runtime
for script_path in plugin_registry.script_paths() {
    if script_path.is_file() {
        // Load the script the same way project scripts are loaded
        // (Use whatever method the ScriptRuntime exposes -- likely load_file or similar)
        if let Err(e) = script_runtime.load_file(&script_path) {
            log::warn!("Failed to load plugin script {}: {e}", script_path.display());
        }
    }
}
```

**NOTE:** Adapt to the actual ScriptRuntime API. Check the existing script loading code in `run_game()` and follow the same pattern.

- [ ] **Step 4: Merge plugin data paths into catalog**

After plugin loading, re-scan catalog with plugin data directories:

```rust
// Re-scan catalog to include plugin data directories
// Plugin rooms, dialogs, items are just additional directories to scan
for (data_type, data_dir) in plugin_registry.data_dirs() {
    if data_dir.is_dir() {
        match data_type.as_str() {
            "rooms" => AssetCatalog::scan_additional_dir(
                &scan_dirs.project_root, &data_dir, "ron", AssetType::Room, &mut catalog
            ),
            "dialogs" => AssetCatalog::scan_additional_dir(
                &scan_dirs.project_root, &data_dir, "toml", AssetType::Dialog, &mut catalog
            ),
            "items" => AssetCatalog::scan_additional_dir(
                &scan_dirs.project_root, &data_dir, "toml", AssetType::Item, &mut catalog
            ),
            _ => {}
        }
    }
}
```

**NOTE:** This requires adding a public `scan_additional_dir()` method to `AssetCatalog`. If that is too invasive, an alternative is to simply rescan with the plugin dirs included. The simplest approach: call the existing private `scan_dir()` through a new public wrapper:

```rust
// In catalog.rs, add:
pub fn scan_additional_dir(
    project_root: &Path,
    dir: &Path,
    extension: &str,
    asset_type: AssetType,
    catalog: &mut AssetCatalog,
) {
    Self::scan_dir(project_root, dir, extension, asset_type, &mut catalog.entries);
}
```

Or make `entries` accessible. Choose whichever fits the existing pattern best.

- [ ] **Step 5: Store plugin_registry in app state**

Add `plugin_registry` to whatever struct holds the game state (likely an ad-hoc local or a struct). It needs to be kept alive for the duration of the game loop for queries like `plugin_registry.list()` (e.g., for debug overlay).

- [ ] **Step 6: Verify compilation**

Run: `cargo check`

- [ ] **Step 7: Commit**

```bash
git add src/main.rs crates/virelai_asset/src/catalog.rs
git commit -m "feat: load plugins at startup, register scripts and merge data"
```

---

### Task 15: Localization in Game Loop

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Add StringTable import**

```rust
use virelai_project::string_table::StringTable;
```

- [ ] **Step 2: Load StringTable at startup**

In `run_game()`, after loading PlayerSettings:

```rust
// Determine active locale
let active_locale = player_settings.locale.as_deref()
    .unwrap_or(&ctx.localization_config().default_locale);

// Load string table (None if localization not configured or locale file missing)
let string_table = if ctx.locales_dir().is_dir() {
    match StringTable::load(&ctx.locales_dir(), active_locale) {
        Ok(table) => {
            log::info!("Loaded {} locale: {} entries", table.locale(), table.len());
            Some(table)
        }
        Err(e) => {
            log::warn!("Failed to load locale '{}': {e}", active_locale);
            None
        }
    }
} else {
    None
};
```

- [ ] **Step 3: Add resolve_dialog_text() function**

Add a helper function (can be a standalone function or on a helper module):

```rust
/// Resolve dialog text using localization.
/// Checks text_key against the string table first, then falls back to inline text.
fn resolve_dialog_text(
    text_key: Option<&str>,
    inline_text: Option<&str>,
    string_table: Option<&StringTable>,
) -> String {
    if let Some(key) = text_key {
        if let Some(table) = string_table {
            if let Some(translation) = table.get(key) {
                return translation.to_string();
            }
            log::warn!("Missing translation for key: {key}");
        }
    }
    inline_text.unwrap_or("").to_string()
}
```

- [ ] **Step 4: Replace direct node.text access in dialog display**

Search for all places where dialog node text is displayed (look for `node.text` or similar patterns). Replace with:

```rust
let display_text = resolve_dialog_text(
    node.text_key.as_deref(),
    node.text.as_deref(),
    string_table.as_ref(),
);
```

Do the same for `DialogChoice` text:
```rust
let choice_text = resolve_dialog_text(
    choice.text_key.as_deref(),
    Some(&choice.text),
    string_table.as_ref(),
);
```

**NOTE:** There are likely 2-4 call sites: Say node display, Choice list rendering, and possibly AI fallback text display. Update all of them.

- [ ] **Step 5: Add language selector to options menu**

In the options menu rendering code (likely in the Display tab or a new tab), add a language dropdown:

```rust
// Language selector (only if more than 1 locale supported)
let supported = &ctx.localization_config().supported_locales;
if supported.len() > 1 {
    // Render "Language:" label + current locale
    // On selection change:
    //   1. Update player_settings.locale
    //   2. Reload StringTable
    //   3. Save settings
}
```

The implementation depends on the existing menu system. Follow the pattern used for resolution/fullscreen dropdowns. When the player selects a new locale:

```rust
// Reload string table on locale change
string_table = StringTable::load(&ctx.locales_dir(), &new_locale).ok();
player_settings.locale = Some(new_locale.to_string());
player_settings.save_to_file(&ctx.saves_dir().join("settings.toml")).ok();
```

- [ ] **Step 6: Verify compilation**

Run: `cargo check`

- [ ] **Step 7: Commit**

```bash
git add src/main.rs
git commit -m "feat: add localization with StringTable lookup and language selector"
```

---

### Task 16: Vpak Runtime Loading

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Add VpakReader import**

```rust
use virelai_asset::vpak::VpakReader;
```

- [ ] **Step 2: Check for game.vpak at startup**

In `run_game()`, early in initialization (after finding the binary path):

```rust
// Check for game.vpak next to the binary
let exe_dir = std::env::current_exe()
    .ok()
    .and_then(|p| p.parent().map(|d| d.to_path_buf()));

let vpak_reader = exe_dir.and_then(|dir| {
    let vpak_path = dir.join("game.vpak");
    if vpak_path.is_file() {
        match VpakReader::open(&vpak_path) {
            Ok(reader) => {
                log::info!("Loaded game.vpak with {} entries", reader.list_entries().len());
                Some(reader)
            }
            Err(e) => {
                log::error!("Failed to open game.vpak: {e}");
                None
            }
        }
    } else {
        None
    }
});
```

- [ ] **Step 3: Add read_project_file() indirection**

```rust
/// Read a project file, checking vpak first, then filesystem.
fn read_project_file(
    relative_path: &str,
    vpak_reader: &mut Option<VpakReader>,
    project_root: &std::path::Path,
) -> Result<Vec<u8>, String> {
    // Try vpak first
    if let Some(reader) = vpak_reader.as_mut() {
        if let Some(data) = reader.read_entry(relative_path) {
            return Ok(data);
        }
    }
    // Fall back to filesystem
    let full_path = project_root.join(relative_path);
    std::fs::read(&full_path)
        .map_err(|e| format!("Failed to read {}: {e}", full_path.display()))
}
```

- [ ] **Step 4: Wire into room/dialog/item loading**

Update the room/dialog/item loading code to use `read_project_file()` + `from_bytes()` instead of `from_file()` when a vpak_reader is present. For example:

```rust
// Before (filesystem only):
let room = RoomDef::from_file(&room_path)?;

// After (vpak + filesystem):
let room = if vpak_reader.is_some() {
    let data = read_project_file(&relative_path, &mut vpak_reader, ctx.root())?;
    RoomDef::from_bytes(&data)?
} else {
    RoomDef::from_file(&room_path)?
};
```

Apply this pattern to all loading call sites for rooms, dialogs, items, and locale files.

**NOTE:** The exact call sites depend on how the game loop currently loads these assets. Grep for `from_file`, `from_ron`, `from_toml` in `src/main.rs` and update each.

- [ ] **Step 5: Verify compilation**

Run: `cargo check`

- [ ] **Step 6: Commit**

```bash
git add src/main.rs
git commit -m "feat: add vpak runtime loading with filesystem fallback"
```

---

### Task 17: Editor Extensions

**Files:**
- Modify: `crates/virelai_editor/src/` (asset browser panels)

- [ ] **Step 1: Add Plugin entries to the asset browser**

In the editor's asset browser panel, add a section that lists Plugin entries from the AssetCatalog. Display the plugin name (parsed from the relative path, e.g., `plugins/my_ui_kit/plugin.toml` -> "my_ui_kit").

```rust
// In the asset browser rendering, add a "Plugins" section:
let plugin_entries = catalog.list(AssetType::Plugin);
if !plugin_entries.is_empty() {
    // Render "Plugins" header
    for entry in &plugin_entries {
        // Extract plugin name from path: "plugins/<name>/plugin.toml"
        let name = entry.relative_path
            .strip_prefix("plugins/")
            .and_then(|s| s.split('/').next())
            .unwrap_or(&entry.relative_path);
        // Render plugin name as a read-only list item
    }
}
```

- [ ] **Step 2: Add LocaleTable entries to the asset browser**

Similarly, add a "Locales" section:

```rust
let locale_entries = catalog.list(AssetType::LocaleTable);
if !locale_entries.is_empty() {
    // Render "Locales" header
    for entry in &locale_entries {
        // Display the locale name (e.g., "en.toml" -> "en")
        let name = entry.relative_path
            .strip_prefix("locales/")
            .and_then(|s| s.strip_suffix(".toml"))
            .unwrap_or(&entry.relative_path);
        // Render locale name
    }
}
```

- [ ] **Step 3: No major editor changes needed**

Plugins and locales are primarily runtime/build concerns. The editor just needs to show them in the asset browser for discoverability. No editing UI is needed in Phase 9.

- [ ] **Step 4: Verify compilation**

Run: `cargo check --workspace`

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_editor/
git commit -m "feat: show plugins and locales in editor asset browser"
```

---

### Task 18: Locale Check Command (`virelai check --locale`)

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Add locale check logic to run_check()**

In `run_check()`, add handling for the `--locale` flag. If `locale` is `Some(name)`, load the default and target string tables and compare their keys:

```rust
fn run_check(project_path: Option<String>, locale: Option<String>) {
    let project_toml = resolve_project_toml(project_path);
    let ctx = ProjectContext::load(&project_toml).expect("Failed to load project");

    // ... existing check logic (asset validation, etc.) ...

    // Locale check (if --locale flag is set)
    if let Some(target_locale) = locale {
        check_locale(&ctx, &target_locale);
        return;
    }
}
```

- [ ] **Step 2: Implement check_locale() function**

```rust
fn check_locale(ctx: &ProjectContext, target_locale: &str) {
    use virelai_project::string_table::StringTable;

    let default_locale = &ctx.localization_config().default_locale;
    let locales_dir = ctx.locales_dir();

    // Load default locale
    let default_table = match StringTable::load(&locales_dir, default_locale) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Failed to load default locale '{}': {e}", default_locale);
            std::process::exit(1);
        }
    };

    // Load target locale
    let target_table = match StringTable::load(&locales_dir, target_locale) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Failed to load target locale '{}': {e}", target_locale);
            std::process::exit(1);
        }
    };

    // Compare keys
    let default_keys: std::collections::HashSet<&str> = default_table.keys().collect();
    let target_keys: std::collections::HashSet<&str> = target_table.keys().collect();

    let mut missing: Vec<&str> = default_keys.difference(&target_keys).copied().collect();
    let mut orphaned: Vec<&str> = target_keys.difference(&default_keys).copied().collect();
    missing.sort();
    orphaned.sort();

    // Report
    if !missing.is_empty() {
        println!("Missing translations in '{}' ({} keys):", target_locale, missing.len());
        for key in &missing {
            println!("  - {key}");
        }
    }

    if !orphaned.is_empty() {
        println!("Orphaned keys in '{}' ({} keys):", target_locale, orphaned.len());
        for key in &orphaned {
            println!("  - {key}");
        }
    }

    let total_default = default_keys.len();
    let translated = total_default - missing.len();
    println!(
        "\nSummary: {}/{} keys translated ({:.0}%)",
        translated,
        total_default,
        if total_default > 0 { translated as f64 / total_default as f64 * 100.0 } else { 100.0 }
    );

    if !missing.is_empty() {
        std::process::exit(1);
    }
}
```

- [ ] **Step 3: Verify compilation**

Run: `cargo check`
Expected: compiles. The `virelai check --locale fr` command is wired up.

- [ ] **Step 4: Manual test**

Run: `cargo run -- check --project test_project/project.toml --locale fr`
Expected: reports any missing/orphaned keys between `en.toml` (default) and `fr.toml`.

- [ ] **Step 5: Commit**

```bash
git add src/main.rs
git commit -m "feat: add virelai check --locale for translation coverage validation"
```

---

### Task 19: Final Verification + README Update

**Files:**
- Modify: `README.md`

- [ ] **Step 1: Run full test suite**

```bash
cargo test --workspace
```

Expected: all tests pass across all crates.

- [ ] **Step 2: Run clippy**

```bash
cargo clippy --workspace -- -D warnings
```

Expected: no warnings.

- [ ] **Step 3: Update README**

Add sections for the new features. Under the feature list or a "Features" section:

**Plugin System:**
- Drop plugin folders into `plugins/` with a `plugin.toml` manifest
- Plugins can provide scripts, rooms, dialogs, items, and assets
- Automatic dependency resolution and version checking
- Project files always take precedence over plugin files

**Build Pipeline:**
- `virelai build --target windows` creates a distributable folder with engine binary + `.vpak` archive
- `virelai pack` creates just the `.vpak` data archive
- zstd compression with individually seekable entries
- Runtime automatically loads from `.vpak` if found next to binary

**Localization:**
- String tables in `locales/*.toml` (one file per locale)
- Dialog nodes support `text_key` for localized text lookup with inline fallback
- Language selector in options menu with instant switching
- `[localization]` section in project.toml for supported locales

- [ ] **Step 4: Manual testing checklist**

Verify the following manually:
- [ ] Create `test_project/plugins/example_plugin/` with `plugin.toml` -> plugin loads at startup
- [ ] `virelai run --project test_project/project.toml` shows "Loaded plugin: example_plugin"
- [ ] `virelai pack --project test_project/project.toml` creates `build/game.vpak`
- [ ] `virelai build --target windows --project test_project/project.toml` creates `build/windows/` with .exe + .vpak
- [ ] Run engine next to game.vpak -> loads from archive (verify with log output)
- [ ] Set `text_key` on a dialog node, create matching locale entries -> French text displays when locale = "fr"
- [ ] Options menu shows language dropdown when 2+ locales configured
- [ ] Changing language in options reloads text immediately
- [ ] `virelai check --project test_project/project.toml --locale fr` reports translation coverage

- [ ] **Step 5: Commit**

```bash
git add README.md
git commit -m "docs: update README with plugin, build, and localization features"
```
