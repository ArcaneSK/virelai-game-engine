# Phase 5: Project & Assets — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add project infrastructure: project.toml config, in-memory asset catalog, hot reload, save/load game state, options menu, and CLI subcommands.

**Architecture:** Two new crates (virelai_project, virelai_asset). virelai_project handles three-layer config (engine defaults -> project -> player settings), save/load, and CLI. virelai_asset handles file cataloging, validation, and hot reload via notify. Game loop receives ProjectContext at startup for all path resolution.

**Tech Stack:** Rust 2021, `clap` 4 (CLI), `notify` 7 (file watching), `zstd` 0.13 (save compression), `serde` + `toml` + `ron` (serialization).

---

## File Structure

```
crates/
  virelai_project/
    Cargo.toml
    src/
      lib.rs
      config.rs         # ProjectConfig, DisplayConfig, PathsConfig, MenuTheme, CustomSettingDef, BuildConfig
      context.rs        # ProjectContext -- path resolution, project discovery
      settings.rs       # PlayerSettings, ResolvedSettings, SettingValue
      save.rs           # SaveData, SaveMeta, SaveManager, SaveSlotInfo
    tests/
      config_test.rs
      settings_test.rs
      save_test.rs
  virelai_asset/
    Cargo.toml
    src/
      lib.rs
      catalog.rs        # AssetCatalog, AssetEntry, AssetType
      watcher.rs        # FileWatcher, FileChange, ChangeType
      validation.rs     # validate(), ValidationError, Severity
    tests/
      catalog_test.rs
      validation_test.rs
  virelai_core/src/
    events.rs           # Add ReloadedAssetType, AssetReloaded event variant
test_project/
  project.toml
  data/rooms/tavern.ron
  data/rooms/street.ron
  data/items/rusty_key.toml
  data/items/oil_can.toml
  dialogs/innkeeper.toml
  art/
  audio/
  saves/
src/
  main.rs               # Extended: CLI, project loading, options menu, save/load, hot reload
```

---

### Task 1: Crate Setup & Dependencies

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Create: `crates/virelai_project/Cargo.toml`
- Create: `crates/virelai_project/src/lib.rs`
- Create: `crates/virelai_project/src/config.rs`
- Create: `crates/virelai_project/src/context.rs`
- Create: `crates/virelai_project/src/settings.rs`
- Create: `crates/virelai_project/src/save.rs`
- Create: `crates/virelai_asset/Cargo.toml`
- Create: `crates/virelai_asset/src/lib.rs`
- Create: `crates/virelai_asset/src/catalog.rs`
- Create: `crates/virelai_asset/src/watcher.rs`
- Create: `crates/virelai_asset/src/validation.rs`

- [ ] **Step 1: Add new crates and dependencies to workspace**

Add to root `Cargo.toml`:
```toml
# [workspace] members -- add:
"crates/virelai_project",
"crates/virelai_asset",

# [workspace.dependencies] -- add:
virelai_project = { path = "crates/virelai_project" }
virelai_asset = { path = "crates/virelai_asset" }
clap = { version = "4", features = ["derive"] }
notify = "7"
zstd = "0.13"

# Root [dependencies] -- add:
virelai_project = { workspace = true }
virelai_asset = { workspace = true }
clap = { workspace = true }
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
]
```

The full `[workspace.dependencies]` should include all existing entries plus:
```toml
virelai_project = { path = "crates/virelai_project" }
virelai_asset = { path = "crates/virelai_asset" }
clap = { version = "4", features = ["derive"] }
notify = "7"
zstd = "0.13"
```

The full root `[dependencies]` should include all existing entries plus:
```toml
virelai_project = { workspace = true }
virelai_asset = { workspace = true }
clap = { workspace = true }
```

Note: `clap` is only needed by the root binary (for CLI parsing). `notify` and `zstd` are used by `virelai_asset` and `virelai_project` respectively, not the root binary directly.

- [ ] **Step 2: Create virelai_project crate**

```toml
# crates/virelai_project/Cargo.toml
[package]
name = "virelai_project"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
serde.workspace = true
toml.workspace = true
ron.workspace = true
zstd.workspace = true
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_project/src/lib.rs
pub mod config;
pub mod context;
pub mod settings;
pub mod save;
```

Create empty stub files:
```rust
// crates/virelai_project/src/config.rs
// Project config types -- implemented in Task 3
```

```rust
// crates/virelai_project/src/context.rs
// ProjectContext -- implemented in Task 4
```

```rust
// crates/virelai_project/src/settings.rs
// Player settings and resolved settings -- implemented in Task 5
```

```rust
// crates/virelai_project/src/save.rs
// Save/load system -- implemented in Task 6
```

- [ ] **Step 3: Create virelai_asset crate**

```toml
# crates/virelai_asset/Cargo.toml
[package]
name = "virelai_asset"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
notify.workspace = true
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_asset/src/lib.rs
pub mod catalog;
pub mod watcher;
pub mod validation;
```

Create empty stub files:
```rust
// crates/virelai_asset/src/catalog.rs
// Asset catalog -- implemented in Task 7
```

```rust
// crates/virelai_asset/src/watcher.rs
// File watcher -- implemented in Task 9
```

```rust
// crates/virelai_asset/src/validation.rs
// Validation -- implemented in Task 8
```

- [ ] **Step 4: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles (stub files are fine since they contain only comments)

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock crates/virelai_project/ crates/virelai_asset/
git commit -m "feat: scaffold virelai_project and virelai_asset crates with dependencies"
```

---

### Task 2: ReloadedAssetType & Extended Events (virelai_core)

**Files:**
- Modify: `crates/virelai_core/src/events.rs`

- [ ] **Step 1: Add ReloadedAssetType and AssetReloaded event**

Add to `crates/virelai_core/src/events.rs`, before the `EngineEvent` enum:

```rust
/// Asset types that can be hot-reloaded at runtime.
/// This is a small enum in virelai_core (not the full AssetType from virelai_asset)
/// since virelai_core cannot depend on virelai_asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReloadedAssetType {
    Room,
    Dialog,
    Item,
}
```

Add a new variant to the `EngineEvent` enum:

```rust
    /// An asset file was reloaded from disk (hot reload).
    AssetReloaded { path: String, asset_type: ReloadedAssetType },
```

The full updated `EngineEvent` enum should be:
```rust
#[derive(Debug, Clone)]
pub enum EngineEvent {
    FlagChanged { key: String, value: bool },
    Shutdown,
    Custom { name: String, data: String },
    HotspotInteracted { hotspot_id: String },
    DialogStarted { character_id: String },
    DialogNodeReached { node_id: String, text: String },
    DialogChoiceSelected { choice_index: usize },
    DialogEnded { character_id: String },
    ItemPickedUp { item_id: String },
    ItemRemoved { item_id: String },
    ItemUsedOnHotspot { item_id: String, hotspot_id: String },
    VerbChanged { verb: Verb },
    AssetReloaded { path: String, asset_type: ReloadedAssetType },
}
```

- [ ] **Step 1b: Add `all_flags()` accessor to FlagStore**

Add to `crates/virelai_core/src/flags.rs`, in the `impl FlagStore` block:

```rust
    /// Returns a reference to all stored flags. Used by save system to
    /// serialize the complete flag state without needing to know flag keys in advance.
    pub fn all_flags(&self) -> &HashMap<String, bool> {
        &self.flags
    }
```

This avoids the need to hardcode known flag keys when saving.

- [ ] **Step 2: Verify existing event handlers still compile**

The existing event handler in `src/main.rs` uses a wildcard `_ => {}` match, so it already handles unknown variants. No changes needed to main.rs for this task.

- [ ] **Step 3: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles. The new event variant is added but not yet emitted anywhere.

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_core/src/events.rs crates/virelai_core/src/flags.rs
git commit -m "feat(core): add ReloadedAssetType enum, AssetReloaded event, and FlagStore::all_flags()"
```

---

### Task 3: Project Config Types (TDD) -- virelai_project

**Files:**
- Replace: `crates/virelai_project/src/config.rs`
- Create: `crates/virelai_project/tests/config_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_project/tests/config_test.rs
use virelai_project::config::ProjectConfig;

#[test]
fn parse_full_config() {
    let toml_str = r#"
[project]
name = "Test Game"
version = "0.1.0"
start_room = "tavern"

[display]
width = 1920
height = 1080
fullscreen = true

[audio]
music_volume = 80
sfx_volume = 90

[paths]
rooms = "my_rooms"
dialogs = "my_dialogs"
items = "my_items"
art = "my_art"
audio = "my_audio"
saves = "my_saves"

[menu_theme]
bg_color = [0.0, 0.0, 0.0, 0.8]
panel_color = [0.1, 0.05, 0.05, 1.0]
text_color = [1.0, 0.9, 0.7, 1.0]
highlight_color = [1.0, 0.8, 0.2, 1.0]
font_scale = 2.5
font = "art/ui/my_custom_font.png"
font_glyph_width = 8
font_glyph_height = 12

[[custom_settings]]
id = "text_speed"
name = "Text Speed"
type = "slider"
min = 1
max = 10
default = "5"

[[custom_settings]]
id = "subtitles"
name = "Subtitles"
type = "toggle"
default = "true"

[[custom_settings]]
id = "difficulty"
name = "Difficulty"
type = "choice"
options = ["Easy", "Normal", "Hard"]
default = "Normal"

[build]
compress_saves = true
"#;
    let config: ProjectConfig = toml::from_str(toml_str).expect("Failed to parse full config");
    assert_eq!(config.project.name, "Test Game");
    assert_eq!(config.project.version, "0.1.0");
    assert_eq!(config.project.start_room, "tavern");
    assert_eq!(config.display.width, 1920);
    assert_eq!(config.display.height, 1080);
    assert!(config.display.fullscreen);
    assert_eq!(config.audio.music_volume, 80);
    assert_eq!(config.audio.sfx_volume, 90);
    assert_eq!(config.paths.rooms, "my_rooms");
    assert_eq!(config.paths.dialogs, "my_dialogs");
    assert_eq!(config.paths.items, "my_items");
    assert_eq!(config.paths.art, "my_art");
    assert_eq!(config.paths.audio, "my_audio");
    assert_eq!(config.paths.saves, "my_saves");
    assert_eq!(config.menu_theme.font_scale, 2.5);
    assert_eq!(config.menu_theme.font.as_deref(), Some("art/ui/my_custom_font.png"));
    assert_eq!(config.menu_theme.font_glyph_width, Some(8));
    assert_eq!(config.menu_theme.font_glyph_height, Some(12));
    assert_eq!(config.custom_settings.len(), 3);
    assert_eq!(config.custom_settings[0].id, "text_speed");
    assert_eq!(config.custom_settings[0].setting_type, "slider");
    assert_eq!(config.custom_settings[0].min, Some(1));
    assert_eq!(config.custom_settings[0].max, Some(10));
    assert_eq!(config.custom_settings[1].setting_type, "toggle");
    assert_eq!(config.custom_settings[2].setting_type, "choice");
    assert_eq!(config.custom_settings[2].options, vec!["Easy", "Normal", "Hard"]);
    assert!(config.build.compress_saves);
}

#[test]
fn parse_minimal_config() {
    let toml_str = r#"
[project]
name = "Minimal"
"#;
    let config: ProjectConfig = toml::from_str(toml_str).expect("Failed to parse minimal config");
    assert_eq!(config.project.name, "Minimal");
    assert_eq!(config.project.version, "");
    assert_eq!(config.project.start_room, "");
    // All display/audio fields should be defaults
    assert_eq!(config.display.width, 1280);
    assert_eq!(config.display.height, 720);
    assert!(!config.display.fullscreen);
    assert_eq!(config.audio.music_volume, 100);
    assert_eq!(config.audio.sfx_volume, 100);
    // Paths should be defaults
    assert_eq!(config.paths.rooms, "data/rooms");
    assert_eq!(config.paths.dialogs, "dialogs");
    assert_eq!(config.paths.items, "data/items");
    assert_eq!(config.paths.art, "art");
    assert_eq!(config.paths.audio, "audio");
    assert_eq!(config.paths.saves, "saves");
    // No custom settings
    assert!(config.custom_settings.is_empty());
    // Build defaults
    assert!(!config.build.compress_saves);
}

#[test]
fn defaults_work_for_all_sections() {
    // Completely empty except a project name -- everything else defaults
    let toml_str = "[project]\nname = \"Defaults\"";
    let config: ProjectConfig = toml::from_str(toml_str).expect("Failed to parse defaults config");
    assert_eq!(config.project.name, "Defaults");
    assert_eq!(config.menu_theme.font_scale, 2.0);
    assert!(config.menu_theme.font.is_none());
    assert!(config.menu_theme.font_glyph_width.is_none());
    assert!(config.menu_theme.font_glyph_height.is_none());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_project`
Expected: FAIL -- `ProjectConfig` not found

- [ ] **Step 3: Implement ProjectConfig and all sub-types**

```rust
// crates/virelai_project/src/config.rs
use serde::Deserialize;

/// Top-level project configuration, deserialized from project.toml.
/// All sections are optional with serde defaults.
#[derive(Debug, Clone, Deserialize)]
pub struct ProjectConfig {
    #[serde(default)]
    pub project: ProjectInfo,
    #[serde(default)]
    pub display: DisplayConfig,
    #[serde(default)]
    pub audio: AudioConfig,
    #[serde(default)]
    pub paths: PathsConfig,
    #[serde(default)]
    pub menu_theme: MenuTheme,
    #[serde(default)]
    pub custom_settings: Vec<CustomSettingDef>,
    #[serde(default)]
    pub build: BuildConfig,
}

/// Game identity metadata.
#[derive(Debug, Clone, Deserialize)]
pub struct ProjectInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub start_room: String,
}

impl Default for ProjectInfo {
    fn default() -> Self {
        Self {
            name: String::new(),
            version: String::new(),
            start_room: String::new(),
        }
    }
}

/// Display / window configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct DisplayConfig {
    #[serde(default = "default_width")]
    pub width: u32,
    #[serde(default = "default_height")]
    pub height: u32,
    #[serde(default)]
    pub fullscreen: bool,
}

fn default_width() -> u32 { 1280 }
fn default_height() -> u32 { 720 }

impl Default for DisplayConfig {
    fn default() -> Self {
        Self { width: 1280, height: 720, fullscreen: false }
    }
}

/// Audio volume configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct AudioConfig {
    #[serde(default = "default_volume")]
    pub music_volume: u32,
    #[serde(default = "default_volume")]
    pub sfx_volume: u32,
}

fn default_volume() -> u32 { 100 }

impl Default for AudioConfig {
    fn default() -> Self {
        Self { music_volume: 100, sfx_volume: 100 }
    }
}

/// Path configuration -- all relative to project root.
#[derive(Debug, Clone, Deserialize)]
pub struct PathsConfig {
    #[serde(default = "default_rooms_path")]
    pub rooms: String,
    #[serde(default = "default_dialogs_path")]
    pub dialogs: String,
    #[serde(default = "default_items_path")]
    pub items: String,
    #[serde(default = "default_art_path")]
    pub art: String,
    #[serde(default = "default_audio_path")]
    pub audio: String,
    #[serde(default = "default_saves_path")]
    pub saves: String,
}

fn default_rooms_path() -> String { "data/rooms".to_string() }
fn default_dialogs_path() -> String { "dialogs".to_string() }
fn default_items_path() -> String { "data/items".to_string() }
fn default_art_path() -> String { "art".to_string() }
fn default_audio_path() -> String { "audio".to_string() }
fn default_saves_path() -> String { "saves".to_string() }

impl Default for PathsConfig {
    fn default() -> Self {
        Self {
            rooms: default_rooms_path(),
            dialogs: default_dialogs_path(),
            items: default_items_path(),
            art: default_art_path(),
            audio: default_audio_path(),
            saves: default_saves_path(),
        }
    }
}

/// Menu theme configuration for the options menu.
#[derive(Debug, Clone, Deserialize)]
pub struct MenuTheme {
    #[serde(default = "default_bg_color")]
    pub bg_color: [f32; 4],
    #[serde(default = "default_panel_color")]
    pub panel_color: [f32; 4],
    #[serde(default = "default_text_color")]
    pub text_color: [f32; 4],
    #[serde(default = "default_highlight_color")]
    pub highlight_color: [f32; 4],
    #[serde(default = "default_font_scale")]
    pub font_scale: f32,
    /// Optional custom bitmap font atlas PNG path (relative to project root).
    /// If None, the built-in 8x8 pixel font is used.
    #[serde(default)]
    pub font: Option<String>,
    /// Glyph cell width in pixels (only used when `font` is Some).
    #[serde(default)]
    pub font_glyph_width: Option<u32>,
    /// Glyph cell height in pixels (only used when `font` is Some).
    #[serde(default)]
    pub font_glyph_height: Option<u32>,
}

fn default_bg_color() -> [f32; 4] { [0.0, 0.0, 0.0, 0.7] }
fn default_panel_color() -> [f32; 4] { [0.15, 0.1, 0.1, 0.95] }
fn default_text_color() -> [f32; 4] { [1.0, 1.0, 1.0, 1.0] }
fn default_highlight_color() -> [f32; 4] { [1.0, 0.85, 0.2, 1.0] }
fn default_font_scale() -> f32 { 2.0 }

impl Default for MenuTheme {
    fn default() -> Self {
        Self {
            bg_color: default_bg_color(),
            panel_color: default_panel_color(),
            text_color: default_text_color(),
            highlight_color: default_highlight_color(),
            font_scale: default_font_scale(),
            font: None,
            font_glyph_width: None,
            font_glyph_height: None,
        }
    }
}

/// A developer-defined custom setting in project.toml.
#[derive(Debug, Clone, Deserialize)]
pub struct CustomSettingDef {
    pub id: String,
    pub name: String,
    /// One of: "toggle", "slider", "choice"
    #[serde(rename = "type")]
    pub setting_type: String,
    #[serde(default)]
    pub min: Option<i32>,
    #[serde(default)]
    pub max: Option<i32>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub default: String,
}

/// Build configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct BuildConfig {
    #[serde(default)]
    pub compress_saves: bool,
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self { compress_saves: false }
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_project`
Expected: all 3 config tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_project/src/config.rs crates/virelai_project/tests/config_test.rs
git commit -m "feat(project): add ProjectConfig with all sub-types and TOML deserialization"
```

---

### Task 4: ProjectContext (TDD) -- virelai_project

**Files:**
- Replace: `crates/virelai_project/src/context.rs`
- Add tests inline in context.rs

- [ ] **Step 1: Write failing tests**

Tests will be inline `#[cfg(test)]` in `context.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn resolve_paths_from_root() {
        let config = ProjectConfig {
            project: ProjectInfo { name: "Test".into(), version: "0.1.0".into(), start_room: "tavern".into() },
            paths: PathsConfig::default(),
            ..default_project_config()
        };
        let root = std::env::temp_dir().join("virelai_ctx_test_resolve");
        let _ = fs::create_dir_all(&root);
        let ctx = ProjectContext::from_config(config, root.clone());
        assert_eq!(ctx.root(), root);
        assert_eq!(ctx.rooms_dir(), root.join("data/rooms"));
        assert_eq!(ctx.dialogs_dir(), root.join("dialogs"));
        assert_eq!(ctx.items_dir(), root.join("data/items"));
        assert_eq!(ctx.saves_dir(), root.join("saves"));
        assert_eq!(ctx.art_dir(), root.join("art"));
        assert_eq!(ctx.audio_dir(), root.join("audio"));
        assert_eq!(ctx.start_room(), "tavern");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn discover_project_walks_up() {
        let base = std::env::temp_dir().join("virelai_ctx_test_discover");
        let nested = base.join("sub1").join("sub2");
        let _ = fs::create_dir_all(&nested);
        // Write project.toml at base
        fs::write(base.join("project.toml"), "[project]\nname = \"Found\"").unwrap();
        // Discovery from nested dir should find it
        let result = discover_project_toml(&nested);
        assert!(result.is_some());
        assert_eq!(result.unwrap(), base.join("project.toml"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn discover_project_returns_none_when_missing() {
        let base = std::env::temp_dir().join("virelai_ctx_test_no_project");
        let _ = fs::create_dir_all(&base);
        // No project.toml anywhere in temp -- but we only walk up, so this depends
        // on no project.toml existing in temp ancestors. Use a unique nested path.
        // The function walks up to filesystem root, so it may find one in an ancestor.
        // For a reliable test, we just check the function doesn't panic.
        let _ = discover_project_toml(&base);
        let _ = fs::remove_dir_all(&base);
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_project`
Expected: FAIL -- `ProjectContext` not found

- [ ] **Step 3: Implement ProjectContext and discover_project_toml**

```rust
// crates/virelai_project/src/context.rs
use std::path::{Path, PathBuf};
use crate::config::{
    ProjectConfig, ProjectInfo, DisplayConfig, AudioConfig, PathsConfig,
    MenuTheme, CustomSettingDef, BuildConfig,
};

/// Discover project.toml by walking up directories from `start`.
/// Returns the path to project.toml if found, or None.
pub fn discover_project_toml(start: &Path) -> Option<PathBuf> {
    let mut current = start.to_path_buf();
    loop {
        let candidate = current.join("project.toml");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !current.pop() {
            return None;
        }
    }
}

/// Runtime project coordinator. Created from a ProjectConfig + project root path.
/// Provides resolved absolute paths for all project directories.
pub struct ProjectContext {
    root: PathBuf,
    config: ProjectConfig,
}

impl ProjectContext {
    /// Load a project from a project.toml file path.
    pub fn load(project_toml_path: &Path) -> Result<Self, String> {
        let contents = std::fs::read_to_string(project_toml_path)
            .map_err(|e| format!("Failed to read {}: {e}", project_toml_path.display()))?;
        let config: ProjectConfig = toml::from_str(&contents)
            .map_err(|e| format!("Failed to parse {}: {e}", project_toml_path.display()))?;
        let root = project_toml_path
            .parent()
            .ok_or_else(|| "project.toml has no parent directory".to_string())?
            .to_path_buf();
        Ok(Self { root, config })
    }

    /// Build a ProjectContext from an already-parsed config and root path.
    pub fn from_config(config: ProjectConfig, root: PathBuf) -> Self {
        Self { root, config }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn rooms_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.rooms)
    }

    pub fn dialogs_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.dialogs)
    }

    pub fn items_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.items)
    }

    pub fn saves_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.saves)
    }

    pub fn art_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.art)
    }

    pub fn audio_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.audio)
    }

    pub fn start_room(&self) -> &str {
        &self.config.project.start_room
    }

    pub fn display_config(&self) -> &DisplayConfig {
        &self.config.display
    }

    pub fn audio_config(&self) -> &AudioConfig {
        &self.config.audio
    }

    pub fn menu_theme(&self) -> &MenuTheme {
        &self.config.menu_theme
    }

    pub fn custom_settings(&self) -> &[CustomSettingDef] {
        &self.config.custom_settings
    }

    pub fn build_config(&self) -> &BuildConfig {
        &self.config.build
    }

    pub fn project_name(&self) -> &str {
        &self.config.project.name
    }

    pub fn project_version(&self) -> &str {
        &self.config.project.version
    }

    pub fn config(&self) -> &ProjectConfig {
        &self.config
    }
}

/// Helper for tests -- creates a default ProjectConfig.
#[cfg(test)]
fn default_project_config() -> ProjectConfig {
    ProjectConfig {
        project: ProjectInfo::default(),
        display: DisplayConfig::default(),
        audio: AudioConfig::default(),
        paths: PathsConfig::default(),
        menu_theme: MenuTheme::default(),
        custom_settings: Vec::new(),
        build: BuildConfig::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use crate::config::*;

    #[test]
    fn resolve_paths_from_root() {
        let config = ProjectConfig {
            project: ProjectInfo {
                name: "Test".into(),
                version: "0.1.0".into(),
                start_room: "tavern".into(),
            },
            paths: PathsConfig::default(),
            display: DisplayConfig::default(),
            audio: AudioConfig::default(),
            menu_theme: MenuTheme::default(),
            custom_settings: Vec::new(),
            build: BuildConfig::default(),
        };
        let root = std::env::temp_dir().join("virelai_ctx_test_resolve");
        let _ = fs::create_dir_all(&root);
        let ctx = ProjectContext::from_config(config, root.clone());
        assert_eq!(ctx.root(), root);
        assert_eq!(ctx.rooms_dir(), root.join("data/rooms"));
        assert_eq!(ctx.dialogs_dir(), root.join("dialogs"));
        assert_eq!(ctx.items_dir(), root.join("data/items"));
        assert_eq!(ctx.saves_dir(), root.join("saves"));
        assert_eq!(ctx.art_dir(), root.join("art"));
        assert_eq!(ctx.audio_dir(), root.join("audio"));
        assert_eq!(ctx.start_room(), "tavern");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn discover_project_walks_up() {
        let base = std::env::temp_dir().join("virelai_ctx_test_discover");
        let nested = base.join("sub1").join("sub2");
        let _ = fs::create_dir_all(&nested);
        fs::write(base.join("project.toml"), "[project]\nname = \"Found\"").unwrap();
        let result = discover_project_toml(&nested);
        assert!(result.is_some());
        assert_eq!(result.unwrap(), base.join("project.toml"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn load_project_from_toml_file() {
        let base = std::env::temp_dir().join("virelai_ctx_test_load");
        let _ = fs::create_dir_all(&base);
        let toml_path = base.join("project.toml");
        fs::write(&toml_path, "[project]\nname = \"LoadTest\"\nstart_room = \"lobby\"").unwrap();
        let ctx = ProjectContext::load(&toml_path).expect("Failed to load project");
        assert_eq!(ctx.project_name(), "LoadTest");
        assert_eq!(ctx.start_room(), "lobby");
        assert_eq!(ctx.root(), base);
        let _ = fs::remove_dir_all(&base);
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_project`
Expected: all context tests PASS (plus config tests from Task 3)

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_project/src/context.rs
git commit -m "feat(project): add ProjectContext with path resolution and project discovery"
```

---

### Task 5: Player Settings (TDD) -- virelai_project

**Files:**
- Replace: `crates/virelai_project/src/settings.rs`
- Create: `crates/virelai_project/tests/settings_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_project/tests/settings_test.rs
use virelai_project::config::*;
use virelai_project::settings::*;

#[test]
fn merge_engine_defaults_with_empty_project_and_player() {
    let project = DisplayConfig::default();
    let player = PlayerSettings::default();
    let resolved = ResolvedSettings::merge(&project, &AudioConfig::default(), &player, &[]);
    assert_eq!(resolved.display_width(), 1280);
    assert_eq!(resolved.display_height(), 720);
    assert!(!resolved.fullscreen());
    assert_eq!(resolved.music_volume(), 100);
    assert_eq!(resolved.sfx_volume(), 100);
}

#[test]
fn player_settings_override_project() {
    let project_display = DisplayConfig { width: 1280, height: 720, fullscreen: false };
    let project_audio = AudioConfig { music_volume: 80, sfx_volume: 90 };
    let mut player = PlayerSettings::default();
    player.display.width = Some(1920);
    player.display.height = Some(1080);
    player.display.fullscreen = Some(true);
    player.audio.music_volume = Some(60);
    let resolved = ResolvedSettings::merge(&project_display, &project_audio, &player, &[]);
    assert_eq!(resolved.display_width(), 1920);
    assert_eq!(resolved.display_height(), 1080);
    assert!(resolved.fullscreen());
    assert_eq!(resolved.music_volume(), 60);
    // sfx not overridden -- falls through to project
    assert_eq!(resolved.sfx_volume(), 90);
}

#[test]
fn custom_settings_merge() {
    let defs = vec![
        CustomSettingDef {
            id: "text_speed".into(), name: "Text Speed".into(),
            setting_type: "slider".into(),
            min: Some(1), max: Some(10), options: vec![], default: "5".into(),
        },
        CustomSettingDef {
            id: "subtitles".into(), name: "Subtitles".into(),
            setting_type: "toggle".into(),
            min: None, max: None, options: vec![], default: "true".into(),
        },
    ];
    let mut player = PlayerSettings::default();
    player.custom.insert("text_speed".into(), SettingValue::Int(8));
    let resolved = ResolvedSettings::merge(
        &DisplayConfig::default(), &AudioConfig::default(), &player, &defs,
    );
    // Overridden
    assert_eq!(resolved.get_custom("text_speed"), Some(SettingValue::Int(8)));
    // Fallback to default from def
    assert_eq!(resolved.get_custom("subtitles"), Some(SettingValue::Bool(true)));
    // Unknown
    assert_eq!(resolved.get_custom("nonexistent"), None);
}

#[test]
fn player_settings_round_trip_toml() {
    let mut settings = PlayerSettings::default();
    settings.display.width = Some(1920);
    settings.audio.music_volume = Some(50);
    settings.custom.insert("difficulty".into(), SettingValue::Text("Hard".into()));
    settings.custom.insert("text_speed".into(), SettingValue::Int(7));
    settings.custom.insert("subtitles".into(), SettingValue::Bool(true));

    let toml_str = settings.to_toml().expect("Failed to serialize");
    let loaded = PlayerSettings::from_toml(&toml_str).expect("Failed to deserialize");
    assert_eq!(loaded.display.width, Some(1920));
    assert_eq!(loaded.audio.music_volume, Some(50));
    assert_eq!(loaded.custom.get("difficulty"), Some(&SettingValue::Text("Hard".into())));
    assert_eq!(loaded.custom.get("text_speed"), Some(&SettingValue::Int(7)));
    assert_eq!(loaded.custom.get("subtitles"), Some(&SettingValue::Bool(true)));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_project`
Expected: FAIL -- types not found

- [ ] **Step 3: Implement PlayerSettings, SettingValue, ResolvedSettings**

```rust
// crates/virelai_project/src/settings.rs
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::config::{AudioConfig, CustomSettingDef, DisplayConfig};

/// A setting value -- used for custom developer settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SettingValue {
    Bool(bool),
    Int(i32),
    Text(String),
}

/// Player settings -- deserialized from settings.toml.
/// Uses nested `[display]`, `[audio]`, `[custom]` sections to match the spec.
/// All fields are optional. None means "use project/engine default".
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayerSettings {
    #[serde(default)]
    pub display: PlayerDisplaySettings,
    #[serde(default)]
    pub audio: PlayerAudioSettings,
    #[serde(default)]
    pub custom: HashMap<String, SettingValue>,
}

/// Player display settings (nested under `[display]` in settings.toml).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayerDisplaySettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fullscreen: Option<bool>,
}

/// Player audio settings (nested under `[audio]` in settings.toml).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayerAudioSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music_volume: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sfx_volume: Option<u32>,
}

impl PlayerSettings {
    /// Serialize to TOML string.
    pub fn to_toml(&self) -> Result<String, String> {
        toml::to_string_pretty(self).map_err(|e| format!("Failed to serialize settings: {e}"))
    }

    /// Deserialize from TOML string.
    pub fn from_toml(toml_str: &str) -> Result<Self, String> {
        toml::from_str(toml_str).map_err(|e| format!("Failed to parse settings: {e}"))
    }

    /// Load from a file, returning defaults if the file doesn't exist.
    pub fn load_from_file(path: &std::path::Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(contents) => {
                Self::from_toml(&contents).unwrap_or_else(|e| {
                    log::warn!("Corrupt settings.toml, using defaults: {e}");
                    Self::default()
                })
            }
            Err(_) => Self::default(),
        }
    }

    /// Save to a file.
    pub fn save_to_file(&self, path: &std::path::Path) -> Result<(), String> {
        let toml_str = self.to_toml()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {e}"))?;
        }
        std::fs::write(path, toml_str)
            .map_err(|e| format!("Failed to write settings: {e}"))
    }
}

/// The merged result of engine defaults + project config + player settings.
pub struct ResolvedSettings {
    display_width: u32,
    display_height: u32,
    fullscreen: bool,
    music_volume: u32,
    sfx_volume: u32,
    custom: HashMap<String, SettingValue>,
}

impl ResolvedSettings {
    /// Merge three layers: engine defaults (hardcoded) -> project config -> player settings.
    /// Custom settings use definitions from project config for defaults.
    pub fn merge(
        project_display: &DisplayConfig,
        project_audio: &AudioConfig,
        player: &PlayerSettings,
        custom_defs: &[CustomSettingDef],
    ) -> Self {
        // Build custom settings: start with defaults from defs, then overlay player
        let mut custom = HashMap::new();
        for def in custom_defs {
            let default_value = parse_setting_default(&def.setting_type, &def.default);
            custom.insert(def.id.clone(), default_value);
        }
        for (k, v) in &player.custom {
            custom.insert(k.clone(), v.clone());
        }

        Self {
            display_width: player.display.width.unwrap_or(project_display.width),
            display_height: player.display.height.unwrap_or(project_display.height),
            fullscreen: player.display.fullscreen.unwrap_or(project_display.fullscreen),
            music_volume: player.audio.music_volume.unwrap_or(project_audio.music_volume),
            sfx_volume: player.audio.sfx_volume.unwrap_or(project_audio.sfx_volume),
            custom,
        }
    }

    pub fn display_width(&self) -> u32 { self.display_width }
    pub fn display_height(&self) -> u32 { self.display_height }
    pub fn fullscreen(&self) -> bool { self.fullscreen }
    pub fn music_volume(&self) -> u32 { self.music_volume }
    pub fn sfx_volume(&self) -> u32 { self.sfx_volume }

    pub fn get_custom(&self, id: &str) -> Option<SettingValue> {
        self.custom.get(id).cloned()
    }

    /// Update a display setting (used by options menu).
    pub fn set_display(&mut self, width: u32, height: u32, fullscreen: bool) {
        self.display_width = width;
        self.display_height = height;
        self.fullscreen = fullscreen;
    }

    /// Update a volume setting.
    pub fn set_music_volume(&mut self, vol: u32) { self.music_volume = vol; }
    pub fn set_sfx_volume(&mut self, vol: u32) { self.sfx_volume = vol; }

    /// Update a custom setting.
    pub fn set_custom(&mut self, id: &str, value: SettingValue) {
        self.custom.insert(id.to_string(), value);
    }

    /// Export current state back to a PlayerSettings for saving.
    pub fn to_player_settings(&self) -> PlayerSettings {
        PlayerSettings {
            display: PlayerDisplaySettings {
                width: Some(self.display_width),
                height: Some(self.display_height),
                fullscreen: Some(self.fullscreen),
            },
            audio: PlayerAudioSettings {
                music_volume: Some(self.music_volume),
                sfx_volume: Some(self.sfx_volume),
            },
            custom: self.custom.clone(),
        }
    }
}

/// Parse a default value string into a SettingValue based on setting type.
fn parse_setting_default(setting_type: &str, default: &str) -> SettingValue {
    match setting_type {
        "toggle" => SettingValue::Bool(default.parse::<bool>().unwrap_or(false)),
        "slider" => SettingValue::Int(default.parse::<i32>().unwrap_or(0)),
        "choice" => SettingValue::Text(default.to_string()),
        _ => SettingValue::Text(default.to_string()),
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_project`
Expected: all settings tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_project/src/settings.rs crates/virelai_project/tests/settings_test.rs
git commit -m "feat(project): add PlayerSettings, SettingValue, and three-layer ResolvedSettings merge"
```

---

### Task 6: Save/Load System (TDD) -- virelai_project

**Files:**
- Replace: `crates/virelai_project/src/save.rs`
- Create: `crates/virelai_project/tests/save_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_project/tests/save_test.rs
use std::collections::HashMap;
use virelai_project::save::*;

fn make_test_save() -> SaveData {
    let mut flags = HashMap::new();
    flags.insert("has_key".into(), true);
    flags.insert("talked_to_guard".into(), false);
    SaveData {
        meta: SaveMeta {
            slot: 0,
            timestamp: "2026-04-12T10:00:00Z".into(),
            game_version: "0.1.0".into(),
            engine_version: "0.1.0".into(),
        },
        current_room_id: "tavern".into(),
        player_position: (100.0, 200.0),
        flags,
        inventory: vec!["rusty_key".into(), "oil_can".into()],
    }
}

#[test]
fn round_trip_uncompressed() {
    let dir = std::env::temp_dir().join("virelai_save_test_uncompressed");
    let _ = std::fs::create_dir_all(&dir);
    let data = make_test_save();
    SaveManager::save(0, &data, &dir, false).expect("save failed");
    let loaded = SaveManager::load(0, &dir).expect("load failed");
    assert_eq!(loaded.current_room_id, "tavern");
    assert_eq!(loaded.player_position, (100.0, 200.0));
    assert_eq!(loaded.flags.get("has_key"), Some(&true));
    assert_eq!(loaded.inventory, vec!["rusty_key", "oil_can"]);
    assert_eq!(loaded.meta.slot, 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn round_trip_compressed() {
    let dir = std::env::temp_dir().join("virelai_save_test_compressed");
    let _ = std::fs::create_dir_all(&dir);
    let data = make_test_save();
    SaveManager::save(1, &data, &dir, true).expect("save failed");
    let loaded = SaveManager::load(1, &dir).expect("load failed");
    assert_eq!(loaded.current_room_id, "tavern");
    assert_eq!(loaded.inventory, vec!["rusty_key", "oil_can"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn list_saves() {
    let dir = std::env::temp_dir().join("virelai_save_test_list");
    let _ = std::fs::create_dir_all(&dir);
    let data = make_test_save();
    SaveManager::save(0, &data, &dir, false).unwrap();
    SaveManager::save(2, &data, &dir, false).unwrap();
    let slots = SaveManager::list_saves(&dir);
    let existing: Vec<_> = slots.iter().filter(|s| s.exists).collect();
    assert_eq!(existing.len(), 2);
    assert!(existing.iter().any(|s| s.slot == 0));
    assert!(existing.iter().any(|s| s.slot == 2));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn auto_detect_format() {
    // Save compressed, then rename to test auto-detection
    let dir = std::env::temp_dir().join("virelai_save_test_autodetect");
    let _ = std::fs::create_dir_all(&dir);
    let data = make_test_save();
    // Save compressed (creates .ron.zst)
    SaveManager::save(3, &data, &dir, true).unwrap();
    let loaded = SaveManager::load(3, &dir).unwrap();
    assert_eq!(loaded.current_room_id, "tavern");
    // Save uncompressed (creates .ron)
    SaveManager::save(4, &data, &dir, false).unwrap();
    let loaded = SaveManager::load(4, &dir).unwrap();
    assert_eq!(loaded.current_room_id, "tavern");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn delete_save() {
    let dir = std::env::temp_dir().join("virelai_save_test_delete");
    let _ = std::fs::create_dir_all(&dir);
    let data = make_test_save();
    SaveManager::save(5, &data, &dir, false).unwrap();
    assert!(SaveManager::load(5, &dir).is_ok());
    SaveManager::delete(5, &dir).unwrap();
    assert!(SaveManager::load(5, &dir).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_project`
Expected: FAIL -- `SaveManager` not found

- [ ] **Step 3: Implement SaveData, SaveMeta, SaveManager, SaveSlotInfo**

```rust
// crates/virelai_project/src/save.rs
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
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_project`
Expected: all 5 save tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_project/src/save.rs crates/virelai_project/tests/save_test.rs
git commit -m "feat(project): add SaveManager with RON and zstd-compressed save/load"
```

---

### Task 7: Asset Catalog (TDD) -- virelai_asset

**Files:**
- Replace: `crates/virelai_asset/src/catalog.rs`
- Create: `crates/virelai_asset/tests/catalog_test.rs`

NOTE: `AssetCatalog` takes directory paths directly (not a `ProjectContext` reference) to avoid `virelai_asset` depending on `virelai_project`. The binary crate extracts directories from `ProjectContext` and passes them to the catalog.

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_asset/tests/catalog_test.rs
use std::fs;
use std::path::PathBuf;
use virelai_asset::catalog::*;

fn setup_test_project() -> PathBuf {
    let root = std::env::temp_dir().join("virelai_catalog_test");
    let _ = fs::remove_dir_all(&root);

    let rooms_dir = root.join("data/rooms");
    let dialogs_dir = root.join("dialogs");
    let items_dir = root.join("data/items");
    let art_dir = root.join("art");
    let audio_dir = root.join("audio");

    fs::create_dir_all(&rooms_dir).unwrap();
    fs::create_dir_all(&dialogs_dir).unwrap();
    fs::create_dir_all(&items_dir).unwrap();
    fs::create_dir_all(&art_dir).unwrap();
    fs::create_dir_all(&audio_dir).unwrap();

    fs::write(rooms_dir.join("tavern.ron"), "()").unwrap();
    fs::write(rooms_dir.join("street.ron"), "()").unwrap();
    fs::write(dialogs_dir.join("innkeeper.toml"), "").unwrap();
    fs::write(items_dir.join("rusty_key.toml"), "").unwrap();
    fs::write(items_dir.join("oil_can.toml"), "").unwrap();
    fs::write(art_dir.join("bg.png"), &[0u8; 4]).unwrap();
    fs::write(audio_dir.join("music.ogg"), &[0u8; 4]).unwrap();

    root
}

#[test]
fn scan_finds_all_types() {
    let root = setup_test_project();
    let catalog = AssetCatalog::scan(
        &root,
        &root.join("data/rooms"),
        &root.join("dialogs"),
        &root.join("data/items"),
        &root.join("art"),
        &root.join("audio"),
    );
    assert_eq!(catalog.count(), 7);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn list_by_type() {
    let root = setup_test_project();
    let catalog = AssetCatalog::scan(
        &root,
        &root.join("data/rooms"),
        &root.join("dialogs"),
        &root.join("data/items"),
        &root.join("art"),
        &root.join("audio"),
    );
    assert_eq!(catalog.list(AssetType::Room).len(), 2);
    assert_eq!(catalog.list(AssetType::Dialog).len(), 1);
    assert_eq!(catalog.list(AssetType::Item).len(), 2);
    assert_eq!(catalog.list(AssetType::Texture).len(), 1);
    assert_eq!(catalog.list(AssetType::Audio).len(), 1);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_by_relative_path() {
    let root = setup_test_project();
    let catalog = AssetCatalog::scan(
        &root,
        &root.join("data/rooms"),
        &root.join("dialogs"),
        &root.join("data/items"),
        &root.join("art"),
        &root.join("audio"),
    );
    let entry = catalog.find("data/rooms/tavern.ron");
    assert!(entry.is_some());
    assert_eq!(entry.unwrap().asset_type, AssetType::Room);
    assert!(catalog.find("nonexistent.ron").is_none());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rescan_picks_up_new_files() {
    let root = setup_test_project();
    let mut catalog = AssetCatalog::scan(
        &root,
        &root.join("data/rooms"),
        &root.join("dialogs"),
        &root.join("data/items"),
        &root.join("art"),
        &root.join("audio"),
    );
    assert_eq!(catalog.list(AssetType::Room).len(), 2);
    // Add a new room
    fs::write(root.join("data/rooms/castle.ron"), "()").unwrap();
    catalog.rescan(
        &root,
        &root.join("data/rooms"),
        &root.join("dialogs"),
        &root.join("data/items"),
        &root.join("art"),
        &root.join("audio"),
    );
    assert_eq!(catalog.list(AssetType::Room).len(), 3);
    let _ = fs::remove_dir_all(&root);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_asset`
Expected: FAIL -- `AssetCatalog` not found

- [ ] **Step 3: Implement AssetType, AssetEntry, AssetCatalog**

```rust
// crates/virelai_asset/src/catalog.rs
use std::path::{Path, PathBuf};

/// The type of an asset in the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetType {
    Room,
    Dialog,
    Item,
    Texture,
    Audio,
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

/// In-memory catalog of all project assets, organized by type.
pub struct AssetCatalog {
    entries: Vec<AssetEntry>,
}

impl AssetCatalog {
    /// Scan project directories and classify files by extension and location.
    pub fn scan(
        project_root: &Path,
        rooms_dir: &Path,
        dialogs_dir: &Path,
        items_dir: &Path,
        art_dir: &Path,
        audio_dir: &Path,
    ) -> Self {
        let mut entries = Vec::new();
        Self::scan_dir(project_root, rooms_dir, "ron", AssetType::Room, &mut entries);
        Self::scan_dir(project_root, dialogs_dir, "toml", AssetType::Dialog, &mut entries);
        Self::scan_dir(project_root, items_dir, "toml", AssetType::Item, &mut entries);
        Self::scan_dir(project_root, art_dir, "png", AssetType::Texture, &mut entries);
        Self::scan_dir(project_root, audio_dir, "ogg", AssetType::Audio, &mut entries);
        Self { entries }
    }

    /// Re-scan directories to pick up new/removed files.
    pub fn rescan(
        &mut self,
        project_root: &Path,
        rooms_dir: &Path,
        dialogs_dir: &Path,
        items_dir: &Path,
        art_dir: &Path,
        audio_dir: &Path,
    ) {
        self.entries.clear();
        Self::scan_dir(project_root, rooms_dir, "ron", AssetType::Room, &mut self.entries);
        Self::scan_dir(project_root, dialogs_dir, "toml", AssetType::Dialog, &mut self.entries);
        Self::scan_dir(project_root, items_dir, "toml", AssetType::Item, &mut self.entries);
        Self::scan_dir(project_root, art_dir, "png", AssetType::Texture, &mut self.entries);
        Self::scan_dir(project_root, audio_dir, "ogg", AssetType::Audio, &mut self.entries);
    }

    /// List all assets of a given type.
    pub fn list(&self, asset_type: AssetType) -> Vec<&AssetEntry> {
        self.entries.iter().filter(|e| e.asset_type == asset_type).collect()
    }

    /// Find an asset by its relative path (forward-slash normalized).
    pub fn find(&self, relative_path: &str) -> Option<&AssetEntry> {
        self.entries.iter().find(|e| e.relative_path == relative_path)
    }

    /// Total number of cataloged assets.
    pub fn count(&self) -> usize {
        self.entries.len()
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
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_asset`
Expected: all 4 catalog tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_asset/src/catalog.rs crates/virelai_asset/tests/catalog_test.rs
git commit -m "feat(asset): add AssetCatalog with scan, list, find, rescan"
```

---

### Task 8: Validation (TDD) -- virelai_asset

**Files:**
- Replace: `crates/virelai_asset/src/validation.rs`
- Create: `crates/virelai_asset/tests/validation_test.rs`

NOTE: Validation takes simple data (sets of known ID strings) rather than full engine types. The binary crate extracts ID sets from loaded engines and passes them to the validator. This avoids `virelai_asset` depending on `virelai_scene`, `virelai_dialog`, or `virelai_inventory`.

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_asset/tests/validation_test.rs
use std::collections::HashSet;
use virelai_asset::validation::*;

#[test]
fn detect_missing_room_refs() {
    // Room "tavern" has an exit to "castle", but "castle" is not a known room
    let known_rooms: HashSet<String> = ["tavern", "street"].iter().map(|s| s.to_string()).collect();
    let exit_targets: Vec<(String, String)> = vec![
        ("tavern".into(), "street".into()),   // valid
        ("tavern".into(), "castle".into()),   // missing!
    ];
    let errors = validate(
        &known_rooms,
        &HashSet::new(),
        &HashSet::new(),
        &exit_targets,
        &[],
        &[],
        &[],
        &HashSet::new(),
        &[],
    );
    assert!(errors.iter().any(|e| e.severity == Severity::Error && e.message.contains("castle")));
}

#[test]
fn detect_missing_dialog_refs() {
    let known_dialogs: HashSet<String> = ["innkeeper"].iter().map(|s| s.to_string()).collect();
    let dialog_refs: Vec<(String, String)> = vec![
        ("tavern".into(), "innkeeper".into()),  // valid
        ("tavern".into(), "merchant".into()),   // missing!
    ];
    let errors = validate(
        &HashSet::new(),
        &known_dialogs,
        &HashSet::new(),
        &[],
        &dialog_refs,
        &[],
        &[],
        &HashSet::new(),
        &[],
    );
    assert!(errors.iter().any(|e| e.severity == Severity::Error && e.message.contains("merchant")));
}

#[test]
fn detect_missing_item_refs() {
    let known_items: HashSet<String> = ["rusty_key"].iter().map(|s| s.to_string()).collect();
    let pickup_refs: Vec<(String, String)> = vec![
        ("tavern".into(), "rusty_key".into()),   // valid
        ("street".into(), "gold_coin".into()),   // missing!
    ];
    let errors = validate(
        &HashSet::new(),
        &HashSet::new(),
        &known_items,
        &[],
        &[],
        &pickup_refs,
        &[],
        &HashSet::new(),
        &[],
    );
    assert!(errors.iter().any(|e| e.severity == Severity::Error && e.message.contains("gold_coin")));
}

#[test]
fn clean_project_has_no_errors() {
    let known_rooms: HashSet<String> = ["tavern", "street"].iter().map(|s| s.to_string()).collect();
    let known_dialogs: HashSet<String> = ["innkeeper"].iter().map(|s| s.to_string()).collect();
    let known_items: HashSet<String> = ["rusty_key"].iter().map(|s| s.to_string()).collect();
    let exit_targets = vec![("tavern".into(), "street".into())];
    let dialog_refs = vec![("tavern".into(), "innkeeper".into())];
    let pickup_refs = vec![("tavern".into(), "rusty_key".into())];
    let errors = validate(
        &known_rooms,
        &known_dialogs,
        &known_items,
        &exit_targets,
        &dialog_refs,
        &pickup_refs,
        &[],
        &HashSet::new(),
        &[],
    );
    let real_errors: Vec<_> = errors.iter().filter(|e| e.severity == Severity::Error).collect();
    assert!(real_errors.is_empty(), "Expected no errors, got: {:?}", real_errors);
}

#[test]
fn detect_missing_use_on_hotspot() {
    let known_items: HashSet<String> = ["oil_can"].iter().map(|s| s.to_string()).collect();
    let known_hotspots: HashSet<String> = ["door_hinge"].iter().map(|s| s.to_string()).collect();
    let use_on_refs = vec![
        ("oil_can".into(), "door_hinge".into()),    // valid
        ("oil_can".into(), "broken_lock".into()),   // missing!
    ];
    let errors = validate(
        &HashSet::new(),
        &HashSet::new(),
        &known_items,
        &[],
        &[],
        &[],
        &use_on_refs,
        &known_hotspots,
        &[],
    );
    assert!(errors.iter().any(|e| e.severity == Severity::Error && e.message.contains("broken_lock")));
}

#[test]
fn detect_missing_asset_file() {
    let missing_path = std::path::PathBuf::from("/nonexistent/path/texture.png");
    let asset_files = vec![
        ("art/texture.png".to_string(), missing_path),
    ];
    let errors = validate(
        &HashSet::new(),
        &HashSet::new(),
        &HashSet::new(),
        &[],
        &[],
        &[],
        &[],
        &HashSet::new(),
        &asset_files,
    );
    assert!(errors.iter().any(|e| e.severity == Severity::Error && e.message.contains("art/texture.png")));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_asset`
Expected: FAIL -- `validate` not found

- [ ] **Step 3: Implement validate(), ValidationError, Severity**

```rust
// crates/virelai_asset/src/validation.rs
use std::collections::HashSet;

/// Severity of a validation finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// A single validation error or warning.
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub severity: Severity,
    pub message: String,
    pub source_file: String,
}

/// Validate cross-references between project data.
///
/// Takes sets of known IDs (extracted from loaded data) and reference lists
/// (tuples of source_file, target_id). Returns a list of validation errors.
///
/// Parameters:
/// - `known_rooms` — set of loaded room IDs
/// - `known_dialogs` — set of loaded dialog character IDs
/// - `known_items` — set of loaded item IDs
/// - `exit_targets` — (source_room, target_room) pairs from room exit definitions
/// - `dialog_refs` — (source_room, character_id) pairs from room dialog_ref hotspots
/// - `pickup_refs` — (source_room, item_id) pairs from room pickup_item hotspots
/// - `use_on_refs` — (item_id, hotspot_id) pairs from item use_on definitions
/// - `known_hotspots` — set of all hotspot IDs across all rooms (for use_on validation)
/// - `asset_files` — list of (relative_path, absolute_path) for all cataloged assets to verify on disk
pub fn validate(
    known_rooms: &HashSet<String>,
    known_dialogs: &HashSet<String>,
    known_items: &HashSet<String>,
    exit_targets: &[(String, String)],
    dialog_refs: &[(String, String)],
    pickup_refs: &[(String, String)],
    use_on_refs: &[(String, String)],
    known_hotspots: &HashSet<String>,
    asset_files: &[(String, std::path::PathBuf)],
) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    // Check exit targets reference known rooms
    for (source, target) in exit_targets {
        if !known_rooms.contains(target) {
            errors.push(ValidationError {
                severity: Severity::Error,
                message: format!("Exit target room '{}' not found", target),
                source_file: source.clone(),
            });
        }
    }

    // Check dialog references
    for (source, character_id) in dialog_refs {
        if !known_dialogs.contains(character_id) {
            errors.push(ValidationError {
                severity: Severity::Error,
                message: format!("Dialog reference '{}' not found", character_id),
                source_file: source.clone(),
            });
        }
    }

    // Check pickup item references
    for (source, item_id) in pickup_refs {
        if !known_items.contains(item_id) {
            errors.push(ValidationError {
                severity: Severity::Error,
                message: format!("Pickup item '{}' not found", item_id),
                source_file: source.clone(),
            });
        }
    }

    // Check use_on hotspot references: verify hotspot_id exists in some room's hotspot list
    for (item_id, hotspot_id) in use_on_refs {
        if !known_hotspots.contains(hotspot_id) {
            errors.push(ValidationError {
                severity: Severity::Error,
                message: format!(
                    "Item '{}' has use_on target hotspot '{}' which does not exist in any room",
                    item_id, hotspot_id
                ),
                source_file: item_id.clone(),
            });
        }
    }

    // Check file existence for all cataloged asset entries
    for (relative_path, absolute_path) in asset_files {
        if !absolute_path.is_file() {
            errors.push(ValidationError {
                severity: Severity::Error,
                message: format!("Referenced asset file does not exist on disk: {}", relative_path),
                source_file: relative_path.clone(),
            });
        }
    }

    errors
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_asset`
Expected: all 6 validation tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_asset/src/validation.rs crates/virelai_asset/tests/validation_test.rs
git commit -m "feat(asset): add validation with cross-reference checks for rooms, dialogs, items"
```

---

### Task 9: File Watcher -- virelai_asset

**Files:**
- Replace: `crates/virelai_asset/src/watcher.rs`

NOTE: File watcher tests are inherently flaky due to OS file system event timing. This task provides only a compile-check step. Test manually by running the engine and modifying files.

- [ ] **Step 1: Implement FileWatcher, FileChange, ChangeType**

```rust
// crates/virelai_asset/src/watcher.rs
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Instant;
use notify::{self, RecursiveMode, Watcher};

/// The type of file change detected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeType {
    Created,
    Modified,
    Removed,
}

/// A debounced file change event.
#[derive(Debug, Clone)]
pub struct FileChange {
    pub path: PathBuf,
    pub change_type: ChangeType,
}

/// Watches project directories for file changes using the `notify` crate.
/// Debounces events: changes to the same file within 200ms are coalesced.
pub struct FileWatcher {
    _watcher: notify::RecommendedWatcher,
    rx: mpsc::Receiver<notify::Result<notify::Event>>,
    /// Tracks last event time per path for debouncing.
    pending: HashMap<PathBuf, (Instant, ChangeType)>,
}

/// Debounce window in milliseconds.
const DEBOUNCE_MS: u128 = 200;

impl FileWatcher {
    /// Create a new file watcher that monitors the given directories.
    /// Returns an error if the watcher fails to start (non-fatal -- the engine
    /// should log a warning and continue without hot reload).
    pub fn new(watch_dirs: &[&Path]) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(tx)
            .map_err(|e| format!("Failed to create file watcher: {e}"))?;

        for dir in watch_dirs {
            if dir.is_dir() {
                watcher.watch(dir, RecursiveMode::Recursive)
                    .map_err(|e| format!("Failed to watch {}: {e}", dir.display()))?;
            }
        }

        Ok(Self {
            _watcher: watcher,
            rx,
            pending: HashMap::new(),
        })
    }

    /// Non-blocking poll for file changes. Called once per frame.
    /// Returns debounced, coalesced changes.
    pub fn poll(&mut self) -> Vec<FileChange> {
        let now = Instant::now();

        // Drain all pending events from the channel
        while let Ok(event_result) = self.rx.try_recv() {
            if let Ok(event) = event_result {
                let change_type = match event.kind {
                    notify::EventKind::Create(_) => Some(ChangeType::Created),
                    notify::EventKind::Modify(_) => Some(ChangeType::Modified),
                    notify::EventKind::Remove(_) => Some(ChangeType::Removed),
                    _ => None,
                };

                if let Some(ct) = change_type {
                    for path in event.paths {
                        self.pending.insert(path, (now, ct));
                    }
                }
            }
        }

        // Collect changes that have been stable for > DEBOUNCE_MS
        let mut ready = Vec::new();
        let mut still_pending = HashMap::new();

        for (path, (timestamp, change_type)) in self.pending.drain() {
            if now.duration_since(timestamp).as_millis() >= DEBOUNCE_MS {
                ready.push(FileChange { path, change_type });
            } else {
                still_pending.insert(path, (timestamp, change_type));
            }
        }

        self.pending = still_pending;
        ready
    }
}
```

- [ ] **Step 2: Verify crate compiles**

Run: `cargo check -p virelai_asset`
Expected: compiles

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_asset/src/watcher.rs
git commit -m "feat(asset): add FileWatcher with notify and 200ms debouncing"
```

---

### Task 10: CLI with clap -- src/main.rs

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Add clap imports and CLI struct**

Add to the top of `src/main.rs`, after the existing `use` block:

```rust
use clap::{Parser, Subcommand};

// -- CLI ----------------------------------------------------------------------

#[derive(Parser)]
#[command(name = "virelai", about = "Virelai 2D Adventure Engine")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the game (default if no subcommand given)
    Run {
        /// Path to project.toml (overrides auto-discovery)
        #[arg(long)]
        project: Option<String>,
        /// Enable release mode (compresses saves)
        #[arg(long)]
        release: bool,
    },
    /// Validate project assets and references
    Check {
        /// Path to project.toml (overrides auto-discovery)
        #[arg(long)]
        project: Option<String>,
    },
}
```

- [ ] **Step 2: Replace the `main()` function**

Replace the existing `main()` function with:

```rust
fn main() {
    env_logger::init();

    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Check { project }) => {
            run_check(project);
        }
        Some(Commands::Run { project, release }) => {
            run_game(project, release);
        }
        None => {
            run_game(None, false);
        }
    }
}
```

- [ ] **Step 3: Create run_game() and run_check() stubs**

Add these as new functions in main.rs. `run_game()` wraps the existing `App` and `winit` event loop. `run_check()` is a stub that will be implemented in Task 14.

```rust
/// Run the game with optional project path and release flag.
fn run_game(project_path: Option<String>, release: bool) {
    use virelai_project::context::{discover_project_toml, ProjectContext};
    use virelai_project::settings::{PlayerSettings, ResolvedSettings};
    use virelai_asset::catalog::AssetCatalog;

    // Discover or load project
    let project_toml = project_path
        .map(std::path::PathBuf::from)
        .or_else(|| discover_project_toml(&std::env::current_dir().unwrap_or_default()));

    let (project_ctx, compress_saves) = if let Some(toml_path) = project_toml {
        match ProjectContext::load(&toml_path) {
            Ok(ctx) => {
                log::info!("Loaded project: {} v{}", ctx.project_name(), ctx.project_version());
                let compress = release || ctx.build_config().compress_saves;
                (Some(ctx), compress)
            }
            Err(e) => {
                log::error!("Failed to load project: {e}");
                std::process::exit(1);
            }
        }
    } else {
        log::warn!("No project.toml found, using fallback test data paths");
        (None, false)
    };

    // Scan catalog (if project found)
    let catalog = project_ctx.as_ref().map(|ctx| {
        AssetCatalog::scan(
            ctx.root(),
            &ctx.rooms_dir(),
            &ctx.dialogs_dir(),
            &ctx.items_dir(),
            &ctx.art_dir(),
            &ctx.audio_dir(),
        )
    });

    if let Some(ref cat) = catalog {
        log::info!("Asset catalog: {} assets", cat.count());
    }

    // Load player settings
    let player_settings = project_ctx.as_ref()
        .map(|ctx| PlayerSettings::load_from_file(&ctx.saves_dir().join("settings.toml")))
        .unwrap_or_default();

    // Build resolved settings
    let resolved_settings = project_ctx.as_ref().map(|ctx| {
        ResolvedSettings::merge(
            ctx.display_config(),
            ctx.audio_config(),
            &player_settings,
            ctx.custom_settings(),
        )
    });

    // Run the winit event loop (existing code)
    let event_loop = winit::event_loop::EventLoop::new().expect("Failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App::new(project_ctx, catalog, player_settings, resolved_settings, compress_saves);
    event_loop.run_app(&mut app).expect("Event loop error");
}

/// Run the check command (validates project assets). Implemented in Task 14.
fn run_check(project_path: Option<String>) {
    log::warn!("virelai check not yet implemented");
    let _ = project_path;
    std::process::exit(0);
}
```

- [ ] **Step 4: Update App::new() signature**

Update `App::new()` to accept the new parameters:

```rust
impl App {
    fn new(
        project_ctx: Option<ProjectContext>,
        catalog: Option<AssetCatalog>,
        player_settings: PlayerSettings,
        resolved_settings: Option<ResolvedSettings>,
        compress_saves: bool,
    ) -> Self {
```

Add these fields to the `App` struct:

```rust
    // Project
    project_ctx: Option<virelai_project::context::ProjectContext>,
    catalog: Option<virelai_asset::catalog::AssetCatalog>,
    player_settings: virelai_project::settings::PlayerSettings,
    resolved_settings: Option<virelai_project::settings::ResolvedSettings>,
    compress_saves: bool,
    watcher: Option<virelai_asset::watcher::FileWatcher>,
```

Initialize them in `App::new()`:

```rust
        project_ctx,
        catalog,
        player_settings,
        resolved_settings,
        compress_saves,
        watcher: None,
```

Update the existing `main()` deletion and the old event loop creation inside the removed `main()`. The old code that called `App::new()` with no args is replaced by `run_game()` calling `App::new(...)` with the project parameters.

- [ ] **Step 5: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles. The CLI is wired up but the check command is a stub.

- [ ] **Step 6: Commit**

```bash
git add src/main.rs Cargo.toml
git commit -m "feat: add clap CLI with run/check subcommands and project discovery in main"
```

---

### Task 11: Test Project Structure

**Files:**
- Create: `test_project/project.toml`
- Copy: existing test data into project structure
- Create: `test_project/data/rooms/tavern.ron`
- Create: `test_project/data/rooms/street.ron`
- Create: `test_project/data/items/rusty_key.toml`
- Create: `test_project/data/items/oil_can.toml`
- Create: `test_project/dialogs/innkeeper.toml`
- Create: `test_project/art/` (empty directory with .gitkeep)
- Create: `test_project/audio/` (empty directory with .gitkeep)
- Create: `test_project/saves/` (empty directory with .gitkeep)

- [ ] **Step 1: Create project.toml**

```toml
# test_project/project.toml
[project]
name = "Virelai Test Project"
version = "0.1.0"
start_room = "tavern"

[display]
width = 1280
height = 720

[audio]
music_volume = 80

[paths]
rooms = "data/rooms"
dialogs = "dialogs"
items = "data/items"
art = "art"
audio = "audio"
saves = "saves"

[[custom_settings]]
id = "text_speed"
name = "Text Speed"
type = "slider"
min = 1
max = 10
default = "5"

[[custom_settings]]
id = "subtitles"
name = "Subtitles"
type = "toggle"
default = "true"
```

- [ ] **Step 2: Copy existing room files**

Copy `test_rooms/tavern.ron` to `test_project/data/rooms/tavern.ron`
Copy `test_rooms/street.ron` to `test_project/data/rooms/street.ron`

- [ ] **Step 3: Copy existing item and dialog files**

Copy `test_data/items/rusty_key.toml` to `test_project/data/items/rusty_key.toml`
Copy `test_data/items/oil_can.toml` to `test_project/data/items/oil_can.toml`
Copy `test_data/dialogs/innkeeper.toml` to `test_project/dialogs/innkeeper.toml`

- [ ] **Step 4: Create placeholder directories**

Create `test_project/art/.gitkeep`
Create `test_project/audio/.gitkeep`
Create `test_project/saves/.gitkeep`

- [ ] **Step 5: Verify project loads**

Run: `cargo run -- run --project test_project/project.toml`
Expected: game starts, log shows "Loaded project: Virelai Test Project v0.1.0" and "Asset catalog: N assets"

- [ ] **Step 6: Commit**

```bash
git add test_project/
git commit -m "feat: add test_project with project.toml and proper directory layout"
```

---

### Task 12: Options Menu Rendering

**Files:**
- Modify: `src/main.rs`

This task adds the options menu as an `InteractionMode::OptionsMenu` state. Following the Phase 4 pattern, rendering logic is extracted into free functions.

- [ ] **Step 1: Add OptionsMenu to InteractionMode**

Update the `InteractionMode` enum:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InteractionMode {
    Explore,
    VerbCoin,
    InventoryPanel,
    Dialog,
    ShowText,
    OptionsMenu,
}
```

- [ ] **Step 2: Add options menu state to App**

Add these fields to the `App` struct:

```rust
    // Options menu
    options_tab: usize,        // 0 = Display, 1 = Audio, 2 = Custom
    menu_overlay_tex: usize,   // 1x1 texture created from menu_theme.bg_color
    menu_panel_tex: usize,     // 1x1 texture created from menu_theme.panel_color
```

Initialize in `App::new()`:

```rust
    options_tab: 0,
    menu_overlay_tex: 0,  // placeholder, created in resumed() after renderer is available
    menu_panel_tex: 0,    // placeholder, created in resumed() after renderer is available
```

- [ ] **Step 3: Add menu constants**

Add near the other constants at the top of main.rs:

```rust
const MENU_PANEL_X: f32 = 190.0;
const MENU_PANEL_Y: f32 = 60.0;
const MENU_PANEL_W: f32 = 900.0;
const MENU_PANEL_H: f32 = 600.0;
const MENU_TAB_Y: f32 = 70.0;
const MENU_TAB_HEIGHT: f32 = 30.0;
const MENU_CONTENT_Y: f32 = 120.0;
const MENU_ROW_HEIGHT: f32 = 50.0;
const MENU_LABEL_X: f32 = 220.0;
const MENU_VALUE_X: f32 = 700.0;

const COMMON_RESOLUTIONS: [(u32, u32); 5] = [
    (1280, 720),
    (1366, 768),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
];
```

- [ ] **Step 4: Add free functions for options menu rendering**

Add these free functions (following the Phase 4 pattern for draw_verb_bar, draw_inventory_panel, etc.):

```rust
/// Draw the options menu overlay.
///
/// NOTE on menu theme colors: Since DrawCommand does not support color tinting,
/// we use separate 1x1 colored textures for the overlay and panel backgrounds.
/// These are created at startup in `resumed()` from the menu_theme's bg_color and
/// panel_color values using `renderer.create_solid_texture(color)`. The resulting
/// texture indices (`menu_overlay_tex` and `menu_panel_tex`) are passed here instead
/// of the generic `ui_tex`. The slider bar backgrounds and fills also use `ui_tex`
/// (the existing white 1x1 texture), which is acceptable since they are small elements.
fn draw_options_menu(
    renderer: &mut Renderer,
    font: &BitmapFont,
    ui_tex: usize,
    menu_overlay_tex: usize,
    menu_panel_tex: usize,
    active_tab: usize,
    resolved: &virelai_project::settings::ResolvedSettings,
    custom_defs: &[virelai_project::config::CustomSettingDef],
    menu_theme: &virelai_project::config::MenuTheme,
) {
    // Dark overlay background (uses menu_theme.bg_color via pre-created texture)
    renderer.draw(DrawCommand {
        texture_index: menu_overlay_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(0.0, 0.0),
        size: Vector2::new(1280.0, 720.0),
        depth: 970.0,
        scroll_factor: 0.0,
    });

    // Panel background (uses menu_theme.panel_color via pre-created texture)
    renderer.draw(DrawCommand {
        texture_index: menu_panel_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(MENU_PANEL_X, MENU_PANEL_Y),
        size: Vector2::new(MENU_PANEL_W, MENU_PANEL_H),
        depth: 971.0,
        scroll_factor: 0.0,
    });

    let font_scale = menu_theme.font_scale;

    // Tab labels
    let tabs = ["Display", "Audio", "Custom"];
    let tab_width = 120.0;
    for (i, label) in tabs.iter().enumerate() {
        let tx = MENU_PANEL_X + 20.0 + i as f32 * tab_width;
        let color = if i == active_tab { Color::new(1.0, 0.85, 0.2, 1.0) } else { Color::WHITE };
        font.draw_text(renderer, label, Vector2::new(tx, MENU_TAB_Y), color, font_scale, 973.0);
    }

    // Content based on active tab
    match active_tab {
        0 => draw_display_tab(renderer, font, ui_tex, resolved, font_scale),
        1 => draw_audio_tab(renderer, font, ui_tex, resolved, font_scale),
        2 => draw_custom_tab(renderer, font, ui_tex, resolved, custom_defs, font_scale),
        _ => {}
    }

    // Quit button at bottom
    let quit_y = MENU_PANEL_Y + MENU_PANEL_H - 50.0;
    font.draw_text(renderer, "[ Quit Game ]", Vector2::new(MENU_LABEL_X, quit_y), Color::new(1.0, 0.4, 0.4, 1.0), font_scale, 973.0);
}

fn draw_display_tab(
    renderer: &mut Renderer,
    font: &BitmapFont,
    _ui_tex: usize,
    resolved: &virelai_project::settings::ResolvedSettings,
    font_scale: f32,
) {
    let mut y = MENU_CONTENT_Y;

    // Resolution
    font.draw_text(renderer, "Resolution:", Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0);
    let res_text = format!("< {}x{} >", resolved.display_width(), resolved.display_height());
    font.draw_text(renderer, &res_text, Vector2::new(MENU_VALUE_X, y), Color::WHITE, font_scale, 973.0);
    y += MENU_ROW_HEIGHT;

    // Fullscreen
    font.draw_text(renderer, "Fullscreen:", Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0);
    let fs_text = if resolved.fullscreen() { "ON" } else { "OFF" };
    font.draw_text(renderer, fs_text, Vector2::new(MENU_VALUE_X, y), Color::WHITE, font_scale, 973.0);
}

fn draw_audio_tab(
    renderer: &mut Renderer,
    font: &BitmapFont,
    ui_tex: usize,
    resolved: &virelai_project::settings::ResolvedSettings,
    font_scale: f32,
) {
    let mut y = MENU_CONTENT_Y;

    // Music Volume
    font.draw_text(renderer, "Music Volume:", Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0);
    draw_slider(renderer, font, ui_tex, MENU_VALUE_X, y, resolved.music_volume(), 100, font_scale);
    y += MENU_ROW_HEIGHT;

    // SFX Volume
    font.draw_text(renderer, "SFX Volume:", Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0);
    draw_slider(renderer, font, ui_tex, MENU_VALUE_X, y, resolved.sfx_volume(), 100, font_scale);
}

fn draw_custom_tab(
    renderer: &mut Renderer,
    font: &BitmapFont,
    ui_tex: usize,
    resolved: &virelai_project::settings::ResolvedSettings,
    custom_defs: &[virelai_project::config::CustomSettingDef],
    font_scale: f32,
) {
    use virelai_project::settings::SettingValue;
    let mut y = MENU_CONTENT_Y;

    for def in custom_defs {
        font.draw_text(renderer, &format!("{}:", def.name), Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0);

        match def.setting_type.as_str() {
            "toggle" => {
                let val = match resolved.get_custom(&def.id) {
                    Some(SettingValue::Bool(b)) => b,
                    _ => false,
                };
                let text = if val { "ON" } else { "OFF" };
                font.draw_text(renderer, text, Vector2::new(MENU_VALUE_X, y), Color::WHITE, font_scale, 973.0);
            }
            "slider" => {
                let val = match resolved.get_custom(&def.id) {
                    Some(SettingValue::Int(n)) => n as u32,
                    _ => 0,
                };
                let max = def.max.unwrap_or(10) as u32;
                draw_slider(renderer, font, ui_tex, MENU_VALUE_X, y, val, max, font_scale);
            }
            "choice" => {
                let val = match resolved.get_custom(&def.id) {
                    Some(SettingValue::Text(s)) => s,
                    _ => String::new(),
                };
                let text = format!("< {} >", val);
                font.draw_text(renderer, &text, Vector2::new(MENU_VALUE_X, y), Color::WHITE, font_scale, 973.0);
            }
            _ => {}
        }

        y += MENU_ROW_HEIGHT;
    }

    if custom_defs.is_empty() {
        font.draw_text(renderer, "(No custom settings)", Vector2::new(MENU_LABEL_X, y), Color::new(0.6, 0.6, 0.6, 1.0), font_scale, 973.0);
    }
}

/// Draw a horizontal slider bar with numeric value.
fn draw_slider(
    renderer: &mut Renderer,
    font: &BitmapFont,
    ui_tex: usize,
    x: f32,
    y: f32,
    value: u32,
    max: u32,
    font_scale: f32,
) {
    let bar_width = 150.0;
    let bar_height = 12.0;
    let bar_y = y + 6.0;
    let fill_ratio = if max > 0 { value as f32 / max as f32 } else { 0.0 };

    // Background bar (dark)
    renderer.draw(DrawCommand {
        texture_index: ui_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(x, bar_y),
        size: Vector2::new(bar_width, bar_height),
        depth: 973.0,
        scroll_factor: 0.0,
    });

    // Filled portion (lighter -- same white texture, will look like filled bar)
    if fill_ratio > 0.0 {
        renderer.draw(DrawCommand {
            texture_index: ui_tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: Vector2::new(x + 1.0, bar_y + 1.0),
            size: Vector2::new((bar_width - 2.0) * fill_ratio, bar_height - 2.0),
            depth: 974.0,
            scroll_factor: 0.0,
        });
    }

    // Numeric label
    let label = format!("{}", value);
    font.draw_text(renderer, &label, Vector2::new(x + bar_width + 10.0, y), Color::WHITE, font_scale, 973.0);
}
```

- [ ] **Step 5: Wire Escape key to toggle OptionsMenu**

In the `RedrawRequested` handler, replace the existing Escape handling:

```rust
// Current code:
if self.input.is_key_pressed(KeyCode::Escape) {
    if self.mode != InteractionMode::Explore {
        self.mode = InteractionMode::Explore;
        self.active_text_box = None;
        self.verb_state.coin_visible = false;
        self.inv_selected_slot = None;
    } else {
        self.event_bus.emit(EngineEvent::Shutdown);
        self.should_quit = true;
    }
}

// Replace with:
if self.input.is_key_pressed(KeyCode::Escape) {
    match self.mode {
        InteractionMode::OptionsMenu => {
            // Close menu, save settings
            self.mode = InteractionMode::Explore;
            if let (Some(ref ctx), Some(ref resolved)) = (&self.project_ctx, &self.resolved_settings) {
                let settings = resolved.to_player_settings();
                let path = ctx.saves_dir().join("settings.toml");
                if let Err(e) = settings.save_to_file(&path) {
                    log::warn!("Failed to save settings: {e}");
                }
            }
        }
        InteractionMode::Explore => {
            // Open options menu instead of quitting
            self.mode = InteractionMode::OptionsMenu;
            self.options_tab = 0;
        }
        _ => {
            // Close any other overlay
            self.mode = InteractionMode::Explore;
            self.active_text_box = None;
            self.verb_state.coin_visible = false;
            self.inv_selected_slot = None;
        }
    }
}
```

- [ ] **Step 6: Add options menu rendering to the draw pass**

In the render section, add after the existing UI drawing (after verb bar / inventory / dialog):

```rust
// Options menu
if self.mode == InteractionMode::OptionsMenu {
    if let (Some(ref font), Some(ref ctx), Some(ref resolved)) =
        (&self.bitmap_font, &self.project_ctx, &self.resolved_settings)
    {
        if let Some(renderer) = &mut self.renderer {
            draw_options_menu(
                renderer,
                font,
                self.ui_tex,
                self.menu_overlay_tex,
                self.menu_panel_tex,
                self.options_tab,
                resolved,
                ctx.custom_settings(),
                ctx.menu_theme(),
            );
        }
    }
}
```

- [ ] **Step 7: Add options menu click handling**

Add click handling for the options menu (tab switching, setting changes, quit button). This goes in the `RedrawRequested` section, inside an `if self.mode == InteractionMode::OptionsMenu` block:

```rust
if self.mode == InteractionMode::OptionsMenu && self.input.is_mouse_just_pressed(MouseButton::Left) {
    let mx = screen_mouse.x;
    let my = screen_mouse.y;

    // Tab clicks
    if my >= MENU_TAB_Y && my < MENU_TAB_Y + MENU_TAB_HEIGHT {
        let tab_width = 120.0;
        for i in 0..3 {
            let tx = MENU_PANEL_X + 20.0 + i as f32 * tab_width;
            if mx >= tx && mx < tx + tab_width {
                self.options_tab = i as usize;
            }
        }
    }

    // Quit button
    let quit_y = MENU_PANEL_Y + MENU_PANEL_H - 50.0;
    if my >= quit_y && my < quit_y + 30.0 && mx >= MENU_LABEL_X && mx < MENU_LABEL_X + 200.0 {
        self.event_bus.emit(EngineEvent::Shutdown);
        self.should_quit = true;
    }

    // Display tab: Resolution cycle, Fullscreen toggle
    if self.options_tab == 0 {
        let res_y = MENU_CONTENT_Y;
        if my >= res_y && my < res_y + MENU_ROW_HEIGHT {
            if let Some(ref mut resolved) = self.resolved_settings {
                // Find current resolution index
                let current = (resolved.display_width(), resolved.display_height());
                let idx = COMMON_RESOLUTIONS.iter().position(|r| *r == current).unwrap_or(0);
                // Click left of value = prev, right = next
                let new_idx = if mx < MENU_VALUE_X + 30.0 {
                    if idx == 0 { COMMON_RESOLUTIONS.len() - 1 } else { idx - 1 }
                } else {
                    (idx + 1) % COMMON_RESOLUTIONS.len()
                };
                let (w, h) = COMMON_RESOLUTIONS[new_idx];
                resolved.set_display(w, h, resolved.fullscreen());
                // Resize window
                if let Some(ref window) = self.window {
                    let _ = window.request_inner_size(winit::dpi::LogicalSize::new(w, h));
                }
            }
        }
        let fs_y = MENU_CONTENT_Y + MENU_ROW_HEIGHT;
        if my >= fs_y && my < fs_y + MENU_ROW_HEIGHT {
            if let Some(ref mut resolved) = self.resolved_settings {
                let new_fs = !resolved.fullscreen();
                resolved.set_display(resolved.display_width(), resolved.display_height(), new_fs);
                if let Some(ref window) = self.window {
                    window.set_fullscreen(if new_fs {
                        Some(winit::window::Fullscreen::Borderless(None))
                    } else {
                        None
                    });
                }
            }
        }
    }

    // Audio tab: Volume sliders
    if self.options_tab == 1 {
        let music_y = MENU_CONTENT_Y;
        let sfx_y = MENU_CONTENT_Y + MENU_ROW_HEIGHT;
        if my >= music_y && my < music_y + MENU_ROW_HEIGHT && mx >= MENU_VALUE_X && mx < MENU_VALUE_X + 150.0 {
            if let Some(ref mut resolved) = self.resolved_settings {
                let ratio = ((mx - MENU_VALUE_X) / 150.0).clamp(0.0, 1.0);
                resolved.set_music_volume((ratio * 100.0) as u32);
            }
        }
        if my >= sfx_y && my < sfx_y + MENU_ROW_HEIGHT && mx >= MENU_VALUE_X && mx < MENU_VALUE_X + 150.0 {
            if let Some(ref mut resolved) = self.resolved_settings {
                let ratio = ((mx - MENU_VALUE_X) / 150.0).clamp(0.0, 1.0);
                resolved.set_sfx_volume((ratio * 100.0) as u32);
            }
        }
    }

    // Custom tab: toggle/slider/choice clicks
    if self.options_tab == 2 {
        if let Some(ref ctx) = self.project_ctx {
            let defs = ctx.custom_settings().to_vec();
            for (i, def) in defs.iter().enumerate() {
                let row_y = MENU_CONTENT_Y + i as f32 * MENU_ROW_HEIGHT;
                if my >= row_y && my < row_y + MENU_ROW_HEIGHT {
                    if let Some(ref mut resolved) = self.resolved_settings {
                        use virelai_project::settings::SettingValue;
                        match def.setting_type.as_str() {
                            "toggle" => {
                                let current = match resolved.get_custom(&def.id) {
                                    Some(SettingValue::Bool(b)) => b,
                                    _ => false,
                                };
                                resolved.set_custom(&def.id, SettingValue::Bool(!current));
                            }
                            "slider" => {
                                if mx >= MENU_VALUE_X && mx < MENU_VALUE_X + 150.0 {
                                    let min = def.min.unwrap_or(0);
                                    let max = def.max.unwrap_or(10);
                                    let ratio = ((mx - MENU_VALUE_X) / 150.0).clamp(0.0, 1.0);
                                    let val = min + ((max - min) as f32 * ratio) as i32;
                                    resolved.set_custom(&def.id, SettingValue::Int(val));
                                }
                            }
                            "choice" => {
                                let current = match resolved.get_custom(&def.id) {
                                    Some(SettingValue::Text(s)) => s,
                                    _ => String::new(),
                                };
                                if !def.options.is_empty() {
                                    let idx = def.options.iter().position(|o| *o == current).unwrap_or(0);
                                    let new_idx = (idx + 1) % def.options.len();
                                    resolved.set_custom(&def.id, SettingValue::Text(def.options[new_idx].clone()));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }
}
```

- [ ] **Step 8: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles

- [ ] **Step 9: Commit**

```bash
git add src/main.rs
git commit -m "feat: add options menu with display, audio, and custom settings tabs"
```

---

### Task 13: Integration -- Project-Aware Game Loop

**Files:**
- Modify: `src/main.rs`

This task wires the project context into the game loop: loading assets from catalog entries, starting the file watcher, adding F5/F9 save/load, and auto-save on room transitions.

- [ ] **Step 1: Load assets from catalog in resumed()**

In the `resumed()` method, after creating the renderer, check if a custom font is configured in the menu theme. If `menu_theme.font` is set, load the custom font atlas PNG and construct a BitmapFont using the custom texture and glyph dimensions. Otherwise, use the built-in font (the default `BitmapFont::new()` behavior).

```rust
// In resumed(), after creating the renderer and before asset loading:

// Load custom bitmap font if configured in menu_theme
if let (Some(ref mut renderer), Some(ref ctx)) = (&mut self.renderer, &self.project_ctx) {
    let theme = ctx.menu_theme();
    if let Some(ref font_path) = theme.font {
        let full_path = ctx.root().join(font_path);
        let glyph_w = theme.font_glyph_width.unwrap_or(8);
        let glyph_h = theme.font_glyph_height.unwrap_or(8);
        match renderer.load_texture_file(&full_path) {
            Ok(tex_index) => {
                // Construct BitmapFont with the custom atlas texture and glyph dimensions.
                // NOTE: BitmapFont needs a constructor like `BitmapFont::from_atlas(tex_index, glyph_w, glyph_h)`
                // or equivalently, the implementer should add this to the BitmapFont API.
                // The constructor stores the texture index and glyph cell dimensions,
                // and generates a glyph map assuming the atlas is a standard ASCII grid
                // (same layout as the built-in font, just with custom graphics).
                self.bitmap_font = Some(BitmapFont::from_atlas(renderer, tex_index, glyph_w, glyph_h));
                log::info!("Loaded custom menu font from {}", font_path);
            }
            Err(e) => {
                log::warn!("Failed to load custom font '{}': {e}, using built-in font", font_path);
                // Fall through to use the default built-in font (already created)
            }
        }
    }
}
```

NOTE for implementers: `BitmapFont::from_atlas(renderer, tex_index, glyph_w, glyph_h)` is a new
constructor that creates a BitmapFont using an already-loaded texture atlas instead of generating
the built-in pixel font. It should use the same ASCII grid layout assumption as `BitmapFont::new()`
but with the custom texture index and glyph cell dimensions. If the renderer does not yet have
`load_texture_file()`, use the existing texture loading path (e.g., `renderer.load_texture(path)`).

After creating the bitmap font, add project-aware asset loading. This replaces the existing hardcoded path loading while keeping the fallback:

```rust
// In resumed(), after bitmap font creation and before self.setup_room():

// Load rooms, dialogs, and items from project catalog (or fallback to test paths)
if let Some(ref catalog) = self.catalog {
    use virelai_asset::catalog::AssetType;

    // Load rooms from catalog
    for entry in catalog.list(AssetType::Room) {
        match self.scene_manager.load_room_from_file(&entry.path) {
            Ok(id) => log::info!("Loaded room: {id} from {}", entry.relative_path),
            Err(e) => log::warn!("Failed to load room {}: {e}", entry.relative_path),
        }
    }

    // Load dialogs from catalog
    for entry in catalog.list(AssetType::Dialog) {
        match self.dialog_engine.load_file(&entry.path) {
            Ok(id) => log::info!("Loaded dialog: {id} from {}", entry.relative_path),
            Err(e) => log::warn!("Failed to load dialog {}: {e}", entry.relative_path),
        }
    }

    // Load items from catalog
    for entry in catalog.list(AssetType::Item) {
        match self.item_registry.load_file(&entry.path) {
            Ok(id) => log::info!("Loaded item: {id} from {}", entry.relative_path),
            Err(e) => log::warn!("Failed to load item {}: {e}", entry.relative_path),
        }
    }
} else {
    // Fallback: load from hardcoded test paths (existing behavior)
    // (keep the existing test_rooms/ and test_data/ loading code here)
}
```

- [ ] **Step 1b: Create menu theme colored textures in resumed()**

Add after asset loading in `resumed()`, after the renderer is available:

```rust
// Create menu overlay and panel textures from menu_theme colors.
// Since DrawCommand doesn't support color tinting, we create 1x1 colored
// textures that get stretched to fill the overlay/panel rectangles.
if let (Some(ref mut renderer), Some(ref ctx)) = (&mut self.renderer, &self.project_ctx) {
    let theme = ctx.menu_theme();
    self.menu_overlay_tex = renderer.create_solid_texture(theme.bg_color);
    self.menu_panel_tex = renderer.create_solid_texture(theme.panel_color);
}
```

Note: `Renderer::create_solid_texture([f32; 4]) -> usize` creates a 1x1 RGBA texture
from the given color and returns its texture index. If this method does not yet exist on
the Renderer, it should be added as a thin wrapper: create a 1x1 wgpu texture with the
RGBA8 bytes derived from the `[f32; 4]` color, and return the index (same pattern as the
existing white 1x1 `ui_tex` texture, but with a custom color).

- [ ] **Step 2: Start file watcher in resumed()**

Add after asset loading in `resumed()`:

```rust
// Start file watcher for hot reload
if let Some(ref ctx) = self.project_ctx {
    let rooms = ctx.rooms_dir();
    let dialogs = ctx.dialogs_dir();
    let items = ctx.items_dir();
    match virelai_asset::watcher::FileWatcher::new(&[&rooms, &dialogs, &items]) {
        Ok(w) => {
            log::info!("File watcher started for hot reload");
            self.watcher = Some(w);
        }
        Err(e) => {
            log::warn!("File watcher failed to start, hot reload disabled: {e}");
        }
    }
}
```

- [ ] **Step 3: Add hot reload polling per frame**

Add at the start of the `RedrawRequested` handler, after timing:

```rust
// Poll file watcher for hot reload
if let Some(ref mut watcher) = self.watcher {
    let changes = watcher.poll();
    for change in changes {
        if change.change_type == virelai_asset::watcher::ChangeType::Removed {
            continue; // Don't process removals
        }
        let path = &change.path;
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

        if let Some(ref ctx) = self.project_ctx {
            let is_room = path.starts_with(&ctx.rooms_dir()) && ext == "ron";
            let is_dialog = path.starts_with(&ctx.dialogs_dir()) && ext == "toml";
            let is_item = path.starts_with(&ctx.items_dir()) && ext == "toml";

            if is_room {
                match self.scene_manager.load_room_from_file(path) {
                    Ok(id) => {
                        log::info!("Hot reloaded room: {id}");
                        self.event_bus.emit(EngineEvent::AssetReloaded {
                            path: path.to_string_lossy().to_string(),
                            asset_type: virelai_core::events::ReloadedAssetType::Room,
                        });
                        // If it's the current room, rebuild walk grid and hotspot map
                        if self.scene_manager.current_room_id() == Some(&id) {
                            self.setup_room();
                        }
                    }
                    Err(e) => log::warn!("Hot reload failed for {}: {e}", path.display()),
                }
            } else if is_dialog {
                match self.dialog_engine.load_file(path) {
                    Ok(id) => {
                        log::info!("Hot reloaded dialog: {id}");
                        self.event_bus.emit(EngineEvent::AssetReloaded {
                            path: path.to_string_lossy().to_string(),
                            asset_type: virelai_core::events::ReloadedAssetType::Dialog,
                        });
                    }
                    Err(e) => log::warn!("Hot reload failed for {}: {e}", path.display()),
                }
            } else if is_item {
                match self.item_registry.load_file(path) {
                    Ok(id) => {
                        log::info!("Hot reloaded item: {id}");
                        self.event_bus.emit(EngineEvent::AssetReloaded {
                            path: path.to_string_lossy().to_string(),
                            asset_type: virelai_core::events::ReloadedAssetType::Item,
                        });
                    }
                    Err(e) => log::warn!("Hot reload failed for {}: {e}", path.display()),
                }
            }
        }
    }
}
```

- [ ] **Step 4: Add F5 quick save**

Add in the `RedrawRequested` handler, after the Escape handling:

```rust
// F5: Quick Save
if self.input.is_key_pressed(KeyCode::F5) && self.mode == InteractionMode::Explore {
    self.perform_save(0);
}
```

Add this method to `impl App`:

```rust
fn perform_save(&self, slot: usize) {
    use virelai_project::save::{SaveData, SaveMeta, SaveManager};
    use std::collections::HashMap;

    let saves_dir = self.project_ctx.as_ref()
        .map(|ctx| ctx.saves_dir())
        .unwrap_or_else(|| std::path::PathBuf::from("saves"));

    // Clone all flags from FlagStore using the all_flags() accessor (added in Task 2).
    let flags = self.flags.all_flags().clone();

    let data = SaveData {
        meta: SaveMeta {
            slot,
            timestamp: chrono_timestamp(),
            game_version: self.project_ctx.as_ref()
                .map(|c| c.project_version().to_string())
                .unwrap_or_else(|| "0.0.0".to_string()),
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
        },
        current_room_id: self.scene_manager.current_room_id().unwrap_or("").to_string(),
        player_position: (self.player_pos.x, self.player_pos.y),
        flags,
        inventory: self.inventory.items().to_vec(),
    };

    match SaveManager::save(slot, &data, &saves_dir, self.compress_saves) {
        Ok(()) => log::info!("Saved to slot {slot}"),
        Err(e) => log::warn!("Save failed: {e}"),
    }
}

/// Simple ISO 8601 timestamp (no chrono dependency).
fn chrono_timestamp() -> String {
    // Use a simple format since we don't have the chrono crate
    format!("{}", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0))
}
```

Note: `F5` needs to be added to the key mapping function if not already present. Add `KeyCode::F5` and `KeyCode::F9` to the `map_winit_key()` function.

Add to the `KeyCode` enum in virelai_input if not present, or use winit keys directly.

Actually, since `virelai_input::input_state::KeyCode` may not have F5/F9, use winit's key codes directly for these:

```rust
// In the KeyboardInput handler, add direct checks for F5/F9:
// Store the raw winit key code for F5/F9 detection
```

Alternatively, add F5 and F9 to the `KeyCode` enum and the key mapper. The simplest approach:

Add to `virelai_input`'s `KeyCode` enum:
```rust
F5,
F9,
```

Add to the `map_winit_key()` function in main.rs:
```rust
winit::keyboard::KeyCode::F5 => Some(KeyCode::F5),
winit::keyboard::KeyCode::F9 => Some(KeyCode::F9),
```

- [ ] **Step 5: Add F9 quick load**

Add in the `RedrawRequested` handler:

```rust
// F9: Quick Load
if self.input.is_key_pressed(KeyCode::F9) && self.mode == InteractionMode::Explore {
    self.perform_load(0);
}
```

Add this method to `impl App`:

```rust
fn perform_load(&mut self, slot: usize) {
    use virelai_project::save::SaveManager;

    let saves_dir = self.project_ctx.as_ref()
        .map(|ctx| ctx.saves_dir())
        .unwrap_or_else(|| std::path::PathBuf::from("saves"));

    match SaveManager::load(slot, &saves_dir) {
        Ok(data) => {
            // Restore room
            if self.scene_manager.has_room(&data.current_room_id) {
                self.scene_manager.set_current_room(&data.current_room_id);
            } else {
                log::warn!("Save references room '{}' which is not loaded", data.current_room_id);
                return;
            }

            // Restore player position
            self.player_pos = Vector2::new(data.player_position.0, data.player_position.1);

            // Restore flags
            self.flags = FlagStore::new();
            for (key, value) in &data.flags {
                self.flags.set(key, *value);
            }

            // Restore inventory
            self.inventory = Inventory::new();
            for item_id in &data.inventory {
                self.inventory.add(item_id);
            }

            // Rebuild room state
            self.setup_room();

            // Clear interaction state
            self.mode = InteractionMode::Explore;
            self.active_text_box = None;
            self.dialog_state = None;
            self.verb_state.coin_visible = false;
            self.pending_action = None;
            self.path_follower = None;

            log::info!("Loaded save slot {slot}");
        }
        Err(e) => log::warn!("Load failed: {e}"),
    }
}
```

- [ ] **Step 6: Add auto-save on room transitions**

Find the existing room transition code (where `set_current_room` is called after the player walks to an exit). Add after the room transition succeeds:

```rust
// Auto-save on room transition (slot 99)
self.perform_save(99);
```

- [ ] **Step 7: Add F5 and F9 key codes to virelai_input**

Modify `crates/virelai_input/src/input_state.rs` to add F5 and F9:

```rust
// Add to KeyCode enum:
F5,
F9,
```

Modify `map_winit_key()` in `src/main.rs`:
```rust
winit::keyboard::KeyCode::F5 => Some(KeyCode::F5),
winit::keyboard::KeyCode::F9 => Some(KeyCode::F9),
```

- [ ] **Step 8: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles

- [ ] **Step 9: Commit**

```bash
git add src/main.rs crates/virelai_input/src/input_state.rs
git commit -m "feat: integrate project-aware game loop with hot reload, save/load, and auto-save"
```

---

### Task 14: virelai check Implementation

**Files:**
- Modify: `src/main.rs` (replace `run_check()` stub)

- [ ] **Step 1: Implement run_check()**

Replace the `run_check()` stub with the full implementation:

```rust
fn run_check(project_path: Option<String>) {
    use virelai_project::context::{discover_project_toml, ProjectContext};
    use virelai_asset::catalog::{AssetCatalog, AssetType};
    use virelai_asset::validation::{validate, Severity};
    use std::collections::HashSet;

    // Find and load project
    let project_toml = project_path
        .map(std::path::PathBuf::from)
        .or_else(|| discover_project_toml(&std::env::current_dir().unwrap_or_default()));

    let toml_path = match project_toml {
        Some(p) => p,
        None => {
            eprintln!("Error: No project.toml found");
            std::process::exit(1);
        }
    };

    let ctx = match ProjectContext::load(&toml_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };

    println!("Virelai check: {} v{}", ctx.project_name(), ctx.project_version());

    // Scan catalog
    let catalog = AssetCatalog::scan(
        ctx.root(),
        &ctx.rooms_dir(),
        &ctx.dialogs_dir(),
        &ctx.items_dir(),
        &ctx.art_dir(),
        &ctx.audio_dir(),
    );

    let rooms = catalog.list(AssetType::Room);
    let dialogs = catalog.list(AssetType::Dialog);
    let items = catalog.list(AssetType::Item);
    let textures = catalog.list(AssetType::Texture);
    let audio = catalog.list(AssetType::Audio);

    println!(
        "Assets: {} rooms, {} dialogs, {} items, {} textures, {} audio",
        rooms.len(), dialogs.len(), items.len(), textures.len(), audio.len()
    );

    // Load all data to extract IDs and references
    let mut scene_manager = virelai_scene::scene_manager::SceneManager::new();
    let mut dialog_engine = virelai_dialog::engine::DialogEngine::new();
    let mut item_registry = virelai_inventory::registry::ItemRegistry::new();

    let mut known_rooms = HashSet::new();
    let mut known_dialogs = HashSet::new();
    let mut known_items = HashSet::new();
    let mut known_hotspots = HashSet::new();
    let mut exit_targets = Vec::new();
    let mut dialog_refs = Vec::new();
    let mut pickup_refs = Vec::new();
    let mut use_on_refs = Vec::new();

    for entry in &rooms {
        match scene_manager.load_room_from_file(&entry.path) {
            Ok(id) => {
                // Extract exit targets and references from the room
                if let Some(room) = scene_manager.room(&id) {
                    for exit in &room.exits {
                        exit_targets.push((id.clone(), exit.target_room.clone()));
                    }
                    for hotspot in &room.hotspots {
                        known_hotspots.insert(hotspot.id.clone());
                        if let Some(ref dialog_ref) = hotspot.dialog_ref {
                            dialog_refs.push((id.clone(), dialog_ref.clone()));
                        }
                        if let Some(ref pickup_item) = hotspot.pickup_item {
                            pickup_refs.push((id.clone(), pickup_item.clone()));
                        }
                    }
                }
                known_rooms.insert(id);
            }
            Err(e) => eprintln!("  Failed to load room {}: {e}", entry.relative_path),
        }
    }

    for entry in &dialogs {
        match dialog_engine.load_file(&entry.path) {
            Ok(id) => { known_dialogs.insert(id); }
            Err(e) => eprintln!("  Failed to load dialog {}: {e}", entry.relative_path),
        }
    }

    for entry in &items {
        match item_registry.load_file(&entry.path) {
            Ok(id) => {
                // Extract use_on references from item definitions
                if let Some(item) = item_registry.get(&id) {
                    for (hotspot_id, _) in &item.use_on {
                        use_on_refs.push((id.clone(), hotspot_id.clone()));
                    }
                }
                known_items.insert(id);
            }
            Err(e) => eprintln!("  Failed to load item {}: {e}", entry.relative_path),
        }
    }

    // Collect all cataloged asset file paths for existence checking
    let asset_files: Vec<(String, std::path::PathBuf)> = catalog
        .list(AssetType::Texture).iter()
        .chain(catalog.list(AssetType::Audio).iter())
        .map(|e| (e.relative_path.clone(), e.path.clone()))
        .collect();

    // Run validation
    let errors = validate(
        &known_rooms,
        &known_dialogs,
        &known_items,
        &exit_targets,
        &dialog_refs,
        &pickup_refs,
        &use_on_refs,
        &known_hotspots,
        &asset_files,
    );

    let error_count = errors.iter().filter(|e| e.severity == Severity::Error).count();
    let warning_count = errors.iter().filter(|e| e.severity == Severity::Warning).count();

    if errors.is_empty() {
        println!("All references valid");
    } else {
        for err in &errors {
            let prefix = match err.severity {
                Severity::Error => "ERROR",
                Severity::Warning => "WARN ",
            };
            println!("  {} [{}] {}", prefix, err.source_file, err.message);
        }
    }

    println!("\nResult: {} errors, {} warnings", error_count, warning_count);

    if error_count > 0 {
        std::process::exit(1);
    }
}
```

- [ ] **Step 2: Verify virelai check works with test project**

Run: `cargo run -- check --project test_project/project.toml`
Expected: prints asset summary and validation results, exits with code 0 if no errors

- [ ] **Step 3: Commit**

```bash
git add src/main.rs
git commit -m "feat: implement virelai check with asset validation and formatted report"
```

---

### Task 15: Fallback Mode

**Files:**
- Modify: `src/main.rs`

This task ensures the engine still works when no project.toml is found, falling back to the existing hardcoded test data paths.

- [ ] **Step 1: Verify fallback path in run_game()**

The `run_game()` function already handles the case where no project.toml is found (from Task 10). Verify that when `project_ctx` is `None`:

1. A warning is logged: "No project.toml found, using fallback test data paths"
2. `App::new()` receives `None` for `project_ctx` and `catalog`
3. The `resumed()` method falls back to loading from `test_rooms/` and `test_data/`

- [ ] **Step 2: Ensure resumed() has proper fallback**

In `resumed()`, the asset loading added in Task 13 should have an `else` branch that loads from the old hardcoded paths. Verify this is present:

```rust
if let Some(ref catalog) = self.catalog {
    // ... catalog-based loading (from Task 13) ...
} else {
    // Fallback: load from hardcoded test paths
    let test_rooms = std::path::Path::new("test_rooms");
    if test_rooms.is_dir() {
        for entry in std::fs::read_dir(test_rooms).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("ron") {
                match self.scene_manager.load_room_from_file(&path) {
                    Ok(id) => log::info!("Fallback loaded room: {id}"),
                    Err(e) => log::warn!("Failed to load room {}: {e}", path.display()),
                }
            }
        }
    }
    let test_dialogs = std::path::Path::new("test_data/dialogs");
    if test_dialogs.is_dir() {
        for entry in std::fs::read_dir(test_dialogs).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                match self.dialog_engine.load_file(&path) {
                    Ok(id) => log::info!("Fallback loaded dialog: {id}"),
                    Err(e) => log::warn!("Failed to load dialog {}: {e}", path.display()),
                }
            }
        }
    }
    let test_items = std::path::Path::new("test_data/items");
    if test_items.is_dir() {
        for entry in std::fs::read_dir(test_items).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                match self.item_registry.load_file(&path) {
                    Ok(id) => log::info!("Fallback loaded item: {id}"),
                    Err(e) => log::warn!("Failed to load item {}: {e}", path.display()),
                }
            }
        }
    }
}
```

- [ ] **Step 3: Ensure options menu is safe without project context**

When there is no `project_ctx`, the options menu should either not render or render with engine defaults only. The existing code in Task 12 gates options menu rendering on `self.project_ctx.is_some()` and `self.resolved_settings.is_some()`, so this is already handled. Verify no panics occur.

- [ ] **Step 4: Test fallback mode**

Run from a directory without project.toml:
```bash
cd /tmp && cargo run --manifest-path /path/to/adventure-game-engine/Cargo.toml
```

Expected: warning logged, game starts with test data if `test_rooms/` is accessible from the working directory.

- [ ] **Step 5: Commit**

```bash
git add src/main.rs
git commit -m "feat: ensure fallback mode works without project.toml using test data paths"
```

---

### Task 16: Final Verification

**Files:** None (verification only)

- [ ] **Step 1: Run all tests**

```bash
cargo test --workspace
```

Expected: all tests pass (config, context, settings, save, catalog, validation, plus all existing tests)

- [ ] **Step 2: Run clippy**

```bash
cargo clippy --workspace -- -D warnings
```

Expected: no warnings. Fix any that appear.

- [ ] **Step 3: Manual verification checklist**

Test each of these manually:

1. `cargo run -- run --project test_project/project.toml` -- game starts, loads rooms/dialogs/items from project
2. `cargo run -- check --project test_project/project.toml` -- prints validation report, exits 0
3. Press Escape -- options menu opens (not quit)
4. Click through Display/Audio/Custom tabs -- settings render correctly
5. Change a setting (e.g., click volume slider) -- value updates immediately
6. Press Escape again -- menu closes, settings saved to `test_project/saves/settings.toml`
7. Press F5 -- "Saved to slot 0" logged, save file appears in `test_project/saves/`
8. Walk to a different position, press F9 -- position restored to where F5 was pressed
9. Edit `test_project/data/rooms/tavern.ron` while running -- "Hot reloaded room: tavern" logged
10. Walk through an exit -- auto-save to slot 99 logged
11. Run without project.toml (from different directory) -- warning logged, fallback works
12. `cargo run` with no subcommand -- defaults to run
13. Press Quit in options menu -- game exits cleanly

- [ ] **Step 4: Commit any fixes**

```bash
git add -A
git commit -m "fix: resolve issues found during final Phase 5 verification"
```
