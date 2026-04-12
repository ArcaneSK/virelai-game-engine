# Phase 5: Project & Assets — Design Specification

**Date:** 2026-04-12
**Status:** Draft
**Depends on:** Phase 4 (Adventure Game Systems)

## Overview

Phase 5 adds project infrastructure: a `project.toml` config file, an in-memory asset catalog, hot reload for data files, save/load game state, an options menu with extensible settings, and CLI subcommands. Two new crates (`virelai_project`, `virelai_asset`) plus extensions to existing crates.

**Milestone:** Engine loads a project from `project.toml`. Asset catalog scans and validates project files. Hot reload updates rooms/dialogs/items on file change. Save/load persists game state. Options menu lets players adjust display, audio, and custom settings. `virelai run` and `virelai check` CLI commands work.

**Distribution model:** Engine + Data bundle (Model A). The engine is a compiled binary that reads game data from external files. A future `virelai build` (Phase 9) will package data into a `.pak` bundle for distribution. Phase 5 establishes the project structure that supports this.

## Architecture

**Approach:** Two new crates with clear responsibilities. `virelai_project` handles configuration (three-layer settings, save/load, CLI). `virelai_asset` handles file cataloging and hot reload. The game loop receives a `ProjectContext` at startup and uses it for all path resolution.

**New crates:**
- `virelai_project` — project.toml parsing, player settings, save/load, CLI (clap)
- `virelai_asset` — in-memory asset catalog, file watcher (notify), validation

**Extended crates:**
- `virelai_core` — new event variants for hot reload and save/load
- `virelai_render` — (no changes expected)

**New workspace dependencies:** `clap = { version = "4", features = ["derive"] }`, `notify = "7"`, `zstd = "0.13"`

---

## 1. Three-Layer Configuration

Settings resolve in priority order: engine defaults → project config → player settings. If a player hasn't changed a value, the project default applies. If the project doesn't set it, the engine default applies.

### Layer 1: Engine Defaults (hardcoded)

Built into `virelai_project` as a `const` or `Default` impl:

```
EngineDefaults:
    display_width: 1280
    display_height: 720
    fullscreen: false
    music_volume: 100
    sfx_volume: 100
```

These never change across games.

### Layer 2: Project Config (`project.toml`)

Developer-facing, per-game configuration. Lives at the project root.

```toml
[project]
name = "My Adventure Game"
version = "0.1.0"
start_room = "tavern"

[display]
width = 1280
height = 720
fullscreen = false

[audio]
music_volume = 80
sfx_volume = 100

[paths]
rooms = "data/rooms"
dialogs = "dialogs"
items = "data/items"
art = "art"
audio = "audio"
saves = "saves"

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
default = 5

[[custom_settings]]
id = "subtitles"
name = "Subtitles"
type = "toggle"
default = true

[[custom_settings]]
id = "difficulty"
name = "Difficulty"
type = "choice"
options = ["Easy", "Normal", "Hard"]
default = "Normal"

[build]
compress_saves = false
```

**All sections are optional.** Omitted sections use engine defaults. All paths in `[paths]` are relative to the project root and have defaults:
- rooms: `"data/rooms"`, dialogs: `"dialogs"`, items: `"data/items"`, art: `"art"`, audio: `"audio"`, saves: `"saves"`

**`[menu_theme]`** is entirely optional. If omitted, the engine's default dark theme is used. `font` field is optional — if provided, a custom bitmap font atlas PNG is loaded instead of the built-in 8×8 pixel font. `font_glyph_width` and `font_glyph_height` describe the glyph cell size in the atlas. If `font` is omitted, the built-in font is used regardless of glyph size fields.

**Custom settings types:**
- `toggle` — boolean, rendered as on/off switch
- `slider` — integer with `min` and `max`, rendered as a horizontal bar
- `choice` — string from `options` list, rendered as cycle-through selector

### Layer 3: Player Settings (`settings.toml`)

Runtime, per-player preferences. Written by the options menu. Persisted in the saves directory. Players never edit this directly.

```toml
[display]
width = 1920
height = 1080
fullscreen = true

[audio]
music_volume = 60
sfx_volume = 100

[custom]
text_speed = 7
subtitles = true
difficulty = "Hard"
```

**Types:**

- `ProjectConfig` — deserialized from project.toml. Contains `project: ProjectInfo`, `display: DisplayConfig`, `audio: AudioConfig`, `paths: PathsConfig`, `menu_theme: MenuTheme`, `custom_settings: Vec<CustomSettingDef>`, `build: BuildConfig`. All sections optional with serde defaults.
- `BuildConfig` — `compress_saves: bool` (default false). Extensible for future build settings.
- `PlayerSettings` — deserialized from settings.toml. All fields optional.
- `ResolvedSettings` — the merged result. Methods: `display_width()`, `display_height()`, `fullscreen()`, `music_volume()`, `sfx_volume()`, `get_custom(id) -> Option<SettingValue>`.
- `SettingValue` — enum: `Bool(bool)`, `Int(i32)`, `Text(String)`.
- `CustomSettingDef` — parsed from `[[custom_settings]]`: `id`, `name`, `setting_type` (toggle/slider/choice), `min/max/options/default`.

**ProjectContext** — the runtime coordinator. Created from `ProjectConfig` + project root path.

Methods:
- `load(path: &Path) -> VirelaiResult<Self>` — finds and parses project.toml, resolves all paths
- `root() -> &Path`
- `rooms_dir() -> PathBuf`
- `dialogs_dir() -> PathBuf`
- `items_dir() -> PathBuf`
- `saves_dir() -> PathBuf`
- `art_dir() -> PathBuf`
- `audio_dir() -> PathBuf`
- `start_room() -> &str`
- `display_config() -> &DisplayConfig`
- `menu_theme() -> &MenuTheme`
- `custom_settings() -> &[CustomSettingDef]`

**Discovery:** `virelai run` looks for `project.toml` in the current directory, then walks up parent directories (like `git` finding `.git`). `--project path/to/project.toml` overrides this.

---

## 2. Options Menu

An engine-provided UI rendered with BitmapFont and DrawCommands. Default theme built-in, customizable via `[menu_theme]` in project.toml.

### Menu Structure

- **Display tab:** Resolution (choice from common resolutions), Fullscreen (toggle)
- **Audio tab:** Music Volume (slider 0-100), SFX Volume (slider 0-100)
- **Custom tab:** All developer-registered custom settings, rendered automatically by type
- **Quit button:** at bottom of menu

Tabs are clickable text labels at the top. Settings listed vertically: label on left, control on right. Active tab is highlighted.

### Default Theme

```
MenuTheme {
    bg_color: (0.0, 0.0, 0.0, 0.7)        // dark semi-transparent overlay
    panel_color: (0.15, 0.1, 0.1, 0.95)    // darker solid panel
    text_color: (1.0, 1.0, 1.0, 1.0)       // white
    highlight_color: (1.0, 0.85, 0.2, 1.0) // gold/yellow
    font_scale: 2.0
    font: None                               // use built-in pixel font
}
```

### Interaction

- New `InteractionMode::OptionsMenu` state
- Escape in Explore mode → opens options menu (replaces current quit behavior)
- Escape in OptionsMenu → closes menu, returns to Explore
- Changes take effect immediately (resolution resizes window, volume adjusts audio)
- On close: auto-save `PlayerSettings` to settings.toml

### Controls Rendering

- **Toggle:** label + "ON" / "OFF" text, click to switch
- **Slider:** label + filled bar + numeric value, click/drag to adjust
- **Choice:** label + current value + "<" / ">" arrows, click arrows to cycle

---

## 3. Asset Catalog (`virelai_asset`)

An in-memory catalog of all project assets, organized by type. No SQLite — upgradeable to SQLite backend in a later phase behind the same interface.

### Types

```
enum AssetType { Room, Dialog, Item, Texture, Audio }

struct AssetEntry {
    path: PathBuf,            // Absolute path on disk
    relative_path: String,    // Path relative to project root
    asset_type: AssetType,
}
```

### AssetCatalog

- `scan(project: &ProjectContext) -> Self` — walks project directories, classifies files by extension and location:
  - `.ron` in rooms_dir → Room
  - `.toml` in dialogs_dir → Dialog
  - `.toml` in items_dir → Item
  - `.png` in art_dir → Texture
  - `.ogg` in audio_dir → Audio
- `list(asset_type: AssetType) -> &[AssetEntry]` — all assets of a type
- `find(relative_path: &str) -> Option<&AssetEntry>` — look up by relative path
- `count() -> usize` — total asset count
- `rescan(project: &ProjectContext)` — re-walk directories to pick up new/removed files

### Validation (for `virelai check`)

Validation logic lives in `virelai_asset/src/validation.rs` but takes simple data (sets of known IDs) rather than full engine types. This avoids `virelai_asset` depending on `virelai_scene`, `virelai_dialog`, or `virelai_inventory`. The binary crate extracts ID sets from the loaded engines and passes them to the validator.

`validate(catalog, known_room_ids, known_dialog_ids, known_item_ids) -> Vec<ValidationError>`

### Validation Checks

- All rooms referenced by exit `target_room` fields exist as loaded rooms
- All `dialog_ref` character IDs have matching dialog files
- All `pickup_item` IDs have matching item definitions
- All `use_on` hotspot references exist in at least one room
- All image/audio file paths referenced in data exist on disk
- Warn on unreferenced assets (files in directories not used by any data file)

### ValidationError

```
struct ValidationError {
    severity: Severity,    // Error or Warning
    message: String,
    source_file: String,   // Which file has the problem
}

enum Severity { Error, Warning }
```

---

## 4. Hot Reload

Uses the `notify` crate (v7) for file watching. Watches rooms, dialogs, and items directories. No texture or audio hot reload in Phase 5.

### FileWatcher

```
struct FileWatcher {
    watcher: notify::RecommendedWatcher,
    rx: std::sync::mpsc::Receiver<notify::Result<notify::Event>>,
}
```

- `new(project: &ProjectContext) -> VirelaiResult<Self>` — starts watching rooms_dir, dialogs_dir, items_dir
- `poll() -> Vec<FileChange>` — non-blocking, called once per frame. Drains the receiver channel.

```
struct FileChange {
    path: PathBuf,
    change_type: ChangeType,
}

enum ChangeType { Created, Modified, Removed }
```

### Debouncing

Editors often produce multiple file system events for a single save (write temp file → rename → delete backup). The watcher debounces events: changes to the same file within 200ms are coalesced into a single `Modified` event. The `poll()` method handles this internally.

### Reload Logic (in game loop)

Each frame, call `watcher.poll()`. For each change:
- `.ron` in rooms_dir → `scene_manager.load_room_from_file(path)`, log reload. If it's the current room, rebuild walk grid and hotspot map.
- `.toml` in dialogs_dir → `dialog_engine.load_file(path)`, log reload.
- `.toml` in items_dir → `item_registry.load_file(path)`, log reload.
- On error (malformed file) → log warning, keep previous version. Never crash on hot reload.

### Extended Events

New variants added to `EngineEvent`:
```
AssetReloaded { path: String, asset_type: ReloadedAssetType }
```

`ReloadedAssetType` is a small enum defined in `virelai_core` (not the full `AssetType` from `virelai_asset`), since `virelai_core` cannot depend on `virelai_asset`:
```
enum ReloadedAssetType { Room, Dialog, Item }
```
This covers the three file types that Phase 5 hot-reloads. If texture/audio hot reload is added later, new variants are added here.

---

## 5. Save/Load System

Lives in `virelai_project`. Serializes game state as RON. Dev mode = uncompressed (human-readable), release = zstd compressed.

### SaveData

```
struct SaveData {
    meta: SaveMeta,
    current_room_id: String,
    player_position: (f32, f32),
    flags: HashMap<String, bool>,
    inventory: Vec<String>,
}

struct SaveMeta {
    slot: usize,
    timestamp: String,        // ISO 8601
    game_version: String,     // From project.toml
    engine_version: String,
}
```

No dialog state saved — if the player is mid-dialog, the save captures room/position/flags/inventory. Dialog restarts on load. State that matters lives in flags.

### SaveManager

`SaveManager` is a stateless namespace (all methods are associated functions, no `self`). It does not hold state — the saves directory is passed to each call. This makes it trivially testable and avoids lifetime concerns.

- `save(slot, data, saves_dir, compress) -> VirelaiResult<()>` — writes `save_{slot}.ron` (uncompressed) or `save_{slot}.ron.zst` (compressed)
- `load(slot, saves_dir) -> VirelaiResult<SaveData>` — reads and deserializes. Auto-detects format: tries zstd first, falls back to plain RON.
- `list_saves(saves_dir) -> Vec<SaveSlotInfo>` — returns metadata for all save files
- `delete(slot, saves_dir) -> VirelaiResult<()>`

```
struct SaveSlotInfo {
    slot: usize,
    exists: bool,
    meta: Option<SaveMeta>,   // None if file doesn't exist
}
```

### Compression Toggle

Controlled by `compress_saves` field in project.toml `[build]` section (default: false). Can also be toggled by `virelai run --release`.

```toml
[build]
compress_saves = false
```

**`--release` flag semantics:** `virelai run --release` forces `compress_saves = true` regardless of the project.toml value. It does not affect any other behavior in Phase 5 — logging verbosity and debug overlays are future concerns (Phase 7). The flag exists now to establish the convention.

### Save Triggers

- **F5** → quick save to slot 0
- **F9** → quick load from slot 0
- **Auto-save** → on room transitions, slot 99 (reserved)
- Manual save/load menu deferred to a later phase — Phase 5 uses hotkeys only.

### Load Flow

1. Deserialize `SaveData`
2. Set `scene_manager.set_current_room(data.current_room_id)`
3. Set player position
4. Clear and restore all flags from `data.flags`
5. Clear and restore inventory from `data.inventory`
6. Call `setup_room()` to rebuild walk grid, hotspot map, textures
7. Log: `"Loaded save slot {slot}"`

---

## 6. CLI (clap subcommands)

Single binary with subcommands via `clap` derive API.

### Commands

```
virelai run [--project <path>] [--release]
virelai check [--project <path>]
```

No subcommand defaults to `run`.

### `virelai run`

1. Parse CLI args
2. Find project.toml (from `--project` flag, or walk up from cwd)
3. Parse `ProjectConfig`, build `ProjectContext`
4. Scan `AssetCatalog`
5. Load `PlayerSettings` from saves/settings.toml (or create from defaults)
6. Merge settings: engine defaults → project config → player settings
7. Start `FileWatcher`
8. Enter game loop (existing winit ApplicationHandler)
9. Per frame: poll file watcher, process hot reloads

### `virelai check`

1. Parse CLI args
2. Find and parse project.toml
3. Scan `AssetCatalog`
4. Load all rooms, dialogs, items
5. Run `catalog.validate()` — cross-reference all references
6. Print report:
   ```
   Virelai check: My Adventure Game v0.1.0
   Assets: 12 rooms, 5 dialogs, 8 items, 24 textures, 6 audio
   ✓ All exit references valid
   ✓ All dialog references valid
   ⚠ Item 'oiled_key' referenced by combination but no definition found
   ✗ Texture 'art/characters/guard.png' referenced by room 'guardhouse' not found

   Result: 1 error, 1 warning
   ```
7. Exit code 0 (no errors) or 1 (errors found). Warnings don't cause failure.

### Fallback

If no project.toml is found anywhere, log a warning and fall back to the current hardcoded test data paths. This keeps development working without a project file during engine development.

---

## 7. Game Loop Integration

### Startup Flow (new)

Current: hardcoded paths in `App::new()`.

New:
1. CLI parses args → finds project.toml → builds `ProjectContext`
2. `AssetCatalog::scan()` catalogs all files
3. Load `PlayerSettings` (or create defaults)
4. Build `ResolvedSettings`
5. `App::new()` receives `ProjectContext`, `AssetCatalog`, `PlayerSettings`, `ResolvedSettings`
6. `resumed()` loads all rooms/dialogs/items from catalog entries, initializes bitmap font (with custom font if specified in menu_theme), creates UI textures
7. Start `FileWatcher`

### New App Struct Fields

```
project: ProjectContext
catalog: AssetCatalog
watcher: FileWatcher
player_settings: PlayerSettings
resolved_settings: ResolvedSettings
save_manager: SaveManager
```

### New InteractionMode Variant

`OptionsMenu` added to existing enum:
```
enum InteractionMode { Explore, VerbCoin, InventoryPanel, Dialog, ShowText, OptionsMenu }
```

### Input Changes

- Escape in Explore → `OptionsMenu` (replaces current quit behavior)
- Escape in OptionsMenu → close menu, return to Explore
- F5 → quick save
- F9 → quick load
- Quit available as a button in the options menu

### Per-Frame Additions

- Poll `watcher.poll()` → reload affected systems
- Options menu rendering when in `OptionsMenu` mode

### Test Project

Convert existing test data into a proper project:
```
test_project/
  project.toml
  data/
    rooms/
      tavern.ron
      street.ron
    items/
      rusty_key.toml
      oil_can.toml
  dialogs/
    innkeeper.toml
  saves/
```

The old `test_rooms/` and `test_data/` directories remain for unit tests but the game loop uses the project structure.

---

## 8. New Crate Dependencies

```toml
# Workspace root Cargo.toml additions:
virelai_project = { path = "crates/virelai_project" }
virelai_asset = { path = "crates/virelai_asset" }
clap = { version = "4", features = ["derive"] }
notify = "7"
zstd = "0.13"

# crates/virelai_project/Cargo.toml
[dependencies]
virelai_core.workspace = true
serde.workspace = true
toml.workspace = true
ron.workspace = true
zstd.workspace = true
log.workspace = true

# crates/virelai_asset/Cargo.toml
[dependencies]
virelai_core.workspace = true
notify.workspace = true
log.workspace = true
```

The root binary depends on `virelai_project`, `virelai_asset`, and `clap`.

---

## 9. File Structure

```
crates/
  virelai_project/
    Cargo.toml
    src/
      lib.rs
      config.rs         # ProjectConfig, DisplayConfig, PathsConfig, MenuTheme, CustomSettingDef
      context.rs        # ProjectContext — path resolution, project discovery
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
    events.rs           # Add AssetReloaded event variant
test_project/
  project.toml
  data/rooms/tavern.ron
  data/rooms/street.ron
  data/items/rusty_key.toml
  data/items/oil_can.toml
  dialogs/innkeeper.toml
  saves/
src/
  main.rs               # Rewritten: CLI, project loading, options menu, save/load, hot reload
```

---

## 10. Error Handling

Follows "never crash, always degrade":

- Missing project.toml → warning, fall back to hardcoded test paths
- Invalid project.toml → `VirelaiError::Other(...)`, engine refuses to start with clear message
- Missing settings.toml → create from defaults, no error
- Corrupt settings.toml → warning, reset to defaults
- Save file corrupt → `VirelaiError::Other(...)`, log error, do not load
- Save file version mismatch → warning, attempt to load (missing fields get defaults)
- Hot reload parse error → warning, keep previous version of that file
- Missing asset referenced by data → warning during check, placeholder at runtime
- File watcher fails to start → warning, hot reload disabled, game continues

---

## 11. Testing Strategy

**Unit tests (per crate):**

`virelai_project`:
- Parse project.toml with all fields
- Parse project.toml with minimal fields (defaults)
- Player settings merge with project config
- Custom setting types (toggle, slider, choice)
- SaveData serialize/deserialize round-trip (RON)
- SaveData serialize/deserialize round-trip (compressed)
- Save to slot, list saves, load from slot
- Project discovery (walk up directories)

`virelai_asset`:
- Catalog scan finds files by type
- Catalog list filters by type
- Catalog find by relative path
- Validation detects missing room references
- Validation detects missing dialog references
- Validation detects missing item references
- FileWatcher polls changes (requires temp directory with test files)

**Integration (manual testing):**
- `virelai run` from test_project/ → game loads rooms/dialogs/items from project paths
- `virelai check` from test_project/ → reports clean validation
- Edit tavern.ron while running → room reloads automatically
- F5 saves, F9 loads → game state restored correctly
- Options menu → change volume, close, reopen → setting persisted
- Options menu → change resolution → window resizes
- Custom settings visible in options menu
- No project.toml → fallback to test data with warning
