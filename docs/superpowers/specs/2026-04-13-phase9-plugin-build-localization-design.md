# Phase 9: Plugin System, Build Pipeline & Localization — Design Specification

**Date:** 2026-04-13
**Status:** Draft
**Depends on:** Phase 7 (Dev Tools), Phase 8 (Python Scripting)

## Overview

Phase 9 adds three subsystems: a plugin package system for distributing reusable game extensions, a build/packaging pipeline for creating distributable game bundles, and a localization system for multi-language support. One new crate (`virelai_plugin`) plus extensions to existing crates.

**Milestone:** Plugin packages load from `plugins/` directory with manifest validation and script/data/asset merging. `virelai build --target windows` produces a distributable folder with engine binary + `.vpak` archive. `virelai pack` creates the archive alone. Localization string tables in `locales/*.toml` with opt-in `text_key` on dialog nodes. Language selector in options menu. `virelai check --locale` validates translation completeness.

**Plugin model:** Plugins are organized bundles of Python scripts + data files + assets — no native code loading. They extend the engine via the existing ScriptRuntime and data formats. Like Unity Asset Store packages but simpler — drop a folder in `plugins/`, it just works.

**Build model:** Engine + Data bundle. The engine binary is separate from game data. `virelai build` packages data into a `.vpak` archive (zstd-compressed, individually seekable entries). At runtime, the engine reads from `.vpak` if present, or loose files in dev mode.

**Localization model:** Opt-in. Dialog nodes can use inline `text` (existing) or `text_key` for localized lookup. Both work simultaneously — gradual migration supported. Latin-script locales for Phase 9; CJK/RTL deferred to when TTF rendering exists.

---

## 1. Plugin Package System

### Plugin Directory Structure

A plugin is a subdirectory of `plugins/` containing:

```
plugins/
  my_ui_kit/
    plugin.toml           # Manifest (required)
    scripts/              # Python scripts (loaded by ScriptRuntime)
      ui_helpers.py
    data/
      rooms/              # Additional room RON files
      dialogs/            # Additional dialog TOML files
      items/              # Additional item TOML files
    assets/
      art/                # Textures
      audio/              # Sound files
```

### plugin.toml Manifest

```toml
[plugin]
name = "my_ui_kit"
version = "0.2.0"
author = "Someone"
description = "Custom UI components for adventure games"
engine_version = "0.1.x"     # Semver compatibility range
dependencies = []              # Other plugin names (optional)

[provides]
scripts = ["scripts/ui_helpers.py"]
rooms = ["data/rooms/"]
items = ["data/items/"]
```

### PluginManifest Type

```
PluginManifest {
    name: String,
    version: String,
    author: Option<String>,
    description: Option<String>,
    engine_version: String,
    dependencies: Vec<String>,
    provides: PluginProvides,
}

PluginProvides {
    scripts: Vec<String>,
    rooms: Vec<String>,
    dialogs: Vec<String>,
    items: Vec<String>,
}
```

### Plugin Loading Flow

1. Scan `plugins/` for subdirectories containing `plugin.toml`
2. Parse each manifest, check engine version compatibility (semver range check)
3. Resolve dependency order (topological sort — error on cycles)
4. For each plugin in order:
   - Register scripts with ScriptRuntime (same as project scripts)
   - Merge data paths into AssetCatalog (plugin rooms discoverable alongside project rooms)
   - Merge asset paths (plugin textures, audio accessible to the engine)
5. Emit `PluginLoaded { name, version }` event per plugin
6. On failure: log warning, emit `PluginError { name, reason }`, skip plugin, continue

### PluginRegistry

```
PluginRegistry {
    plugins: Vec<LoadedPlugin>,
}

LoadedPlugin {
    manifest: PluginManifest,
    root_dir: PathBuf,
}
```

Methods:
- `load_all(plugins_dir, engine_version) -> Vec<PluginError>` — discovers and loads all plugins, returns any errors
- `list() -> &[LoadedPlugin]` — all loaded plugins
- `get(name) -> Option<&LoadedPlugin>` — look up by name
- `script_paths() -> Vec<PathBuf>` — all script files from all plugins
- `data_dirs() -> Vec<(AssetType, PathBuf)>` — all data directories to merge into catalog

### Namespace Collision Rules

If a plugin provides a file with the same relative path as a project file (e.g., both have `data/rooms/tavern.ron`):
- **Project files always take precedence** over plugin files
- Among plugins, later plugins (in dependency order) override earlier ones
- A warning is logged for each collision: `"Plugin 'my_plugin' provides data/rooms/tavern.ron but project file takes precedence"`

### Key Design

Plugins don't introduce new code loading. Scripts go through the existing `ScriptRuntime`. Data files use existing parsers. Assets are discovered by `AssetCatalog`. The plugin system is an **organization and discovery** layer on top of existing infrastructure.

### New virelai_plugin Crate

```
crates/virelai_plugin/
  Cargo.toml
  src/
    lib.rs
    manifest.rs    # PluginManifest, TOML parsing, version checking
    registry.rs    # PluginRegistry, LoadedPlugin, dependency resolution
    loader.rs      # discover_plugins(), load_all()
  tests/
    manifest_test.rs
    registry_test.rs
```

Dependencies: `virelai_core`, `serde`, `toml`, `log`.

---

## 2. Build & Packaging Pipeline

### CLI Commands

```
virelai build --target <platform> [--project <path>] [--release]
virelai pack [--project <path>]
```

`build` creates a distributable folder. `pack` creates just the `.vpak` archive.

### Supported Targets (Phase 9)

- `windows` — copies the engine binary + creates `.vpak`. The binary is the one built with `cargo build [--release]`.
- Other targets (`web`, `android`) print "Target not yet supported" — WASM and mobile builds are future work.

No subcommand defaults to `run` (existing behavior).

### .vpak Archive Format

Custom simple format — individually compressed entries with a manifest:

```
Header (20 bytes):
  [4 bytes] Magic: "VPAK"
  [4 bytes] Version: u32 (1)
  [4 bytes] Entry count: u32
  [8 bytes] Manifest offset: u64

Body:
  [... zstd-compressed file data blocks, concatenated ...]

Footer (from manifest_offset to EOF):
  [zstd-compressed JSON manifest: array of VpakEntry]
```

```
VpakEntry {
    path: String,           // relative path, forward slashes
    offset: u64,            // byte offset in file
    size: u64,              // uncompressed size
    compressed_size: u64,   // compressed size
}
```

Each file is individually zstd-compressed. The manifest is a zstd-compressed JSON block at the end of the file, spanning from `manifest_offset` to EOF. The engine reads the header (20 bytes), seeks to `manifest_offset`, reads and decompresses the rest of the file as the manifest, then uses the manifest to seek to individual entries on demand.

### VpakWriter (for virelai build/pack)

```
VpakWriter {
    file: BufWriter<File>,
    entries: Vec<VpakEntry>,
}
```

Methods:
- `new(output_path) -> Result<Self, String>`
- `add_file(relative_path, data: &[u8]) -> Result<(), String>` — compress and append
- `finish() -> Result<(), String>` — write manifest and finalize

### VpakReader (for runtime)

```
VpakReader {
    file: File,
    entries: HashMap<String, VpakEntry>,
}
```

Methods:
- `open(path) -> Result<Self, String>` — read header + manifest
- `read_entry(relative_path) -> Option<Vec<u8>>` — decompress and return
- `list_entries() -> Vec<String>` — all paths in the archive
- `contains(relative_path) -> bool`

### Build Flow

1. Discover project.toml → load ProjectContext
2. Scan AssetCatalog (includes plugins)
3. Collect all files: rooms, dialogs, items, textures, audio, scripts, locale tables
4. Create VpakWriter for `build/<target>/game.vpak`
5. Add each file to the archive
6. Finalize the .vpak
7. Copy engine binary to `build/<target>/` (for `windows`: copy `target/release/virelai.exe`)
8. Log summary: "Built for windows: 42 files, 12.3 MB → 8.1 MB compressed"

### Runtime .vpak Loading

At startup, the engine checks for `game.vpak` next to the binary:
- If found: create VpakReader, use as primary file source
- If not found: use loose files (existing dev mode behavior)

Asset loading gains an indirection layer:
```
fn read_project_file(relative_path) -> Result<Vec<u8>, String>:
    if vpak_reader exists: read from vpak
    else: read from filesystem (project_root + relative_path)
```

Existing `from_file()` methods gain companion `from_bytes()` variants on `RoomDef`, `DialogFile`, `ItemFile` to support loading from the vpak byte buffer.

### Where VpakReader/Writer Live

In `virelai_asset` crate — it's asset infrastructure:
- `crates/virelai_asset/src/vpak.rs` — VpakWriter, VpakReader, VpakEntry, header/manifest format

---

## 3. Localization System

### String Tables

TOML files in `locales/` directory, one per locale:

```toml
# locales/en.toml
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

### StringTable Type

Lives in `virelai_project`:

```
StringTable {
    locale: String,
    entries: HashMap<String, String>,
}
```

Methods:
- `load(locale_dir, locale_name) -> Result<Self, String>` — loads `locales/<name>.toml`
- `load_from_bytes(locale_name, data: &[u8]) -> Result<Self, String>` — for vpak loading
- `get(key) -> Option<&str>` — look up a translation
- `get_or(key, fallback) -> &str` — with fallback
- `keys() -> impl Iterator` — all keys (for validation)
- `locale() -> &str` — which locale this table is for

### DialogNode Extension

```rust
pub struct DialogNode {
    // ... existing fields ...
    #[serde(default)]
    pub text_key: Option<String>,  // e.g., "dialog.innkeeper.greeting"
}
```

Backward compatible via `#[serde(default)]`. Existing dialog files work unchanged.

`DialogChoice` also gains the same field:
```rust
pub struct DialogChoice {
    // ... existing fields ...
    #[serde(default)]
    pub text_key: Option<String>,
}
```

Choice text follows the same resolution: `text_key` lookup → inline `text` fallback. This ensures player-facing choice options are localizable too.

### Text Resolution at Runtime

```
fn resolve_dialog_text(node, string_table) -> String:
    if node.text_key is set:
        if string_table has translation for text_key:
            return translation
        else:
            log warning "Missing translation for key: {key}"
    return node.text (inline fallback) or "" if None
```

Called wherever dialog text is displayed.

### Project Configuration

```toml
[localization]
default_locale = "en"
supported_locales = ["en", "fr", "de"]
```

All fields optional with serde defaults. If `[localization]` is omitted: no localization, inline text only.

```rust
pub struct LocalizationConfig {
    #[serde(default = "default_locale")]
    pub default_locale: String,           // default "en"
    #[serde(default = "default_supported")]
    pub supported_locales: Vec<String>,   // default ["en"]
}
```

### PathsConfig Extension

```rust
pub locales: String,  // default "locales"
```

### PlayerSettings Extension

```rust
pub struct PlayerSettings {
    // ... existing fields ...
    #[serde(default)]
    pub locale: Option<String>,  // overrides project default
}
```

### Options Menu Extension

Add "Language" to the Display tab (or standalone tab if more than 3 locales). Dropdown populated from `supported_locales`. Changing reloads the StringTable — no restart needed.

### virelai check --locale

```
virelai check --locale fr
```

- Load default locale table (en) and target locale table (fr)
- Report keys in default but missing in target (missing translations)
- Report keys in target but not in default (orphaned translations)
- Exit code 1 if missing translations found

### Phase 9 Localization Scope

**Supported:** Latin-script locales (English, French, German, Spanish, Italian, Portuguese, etc.). The existing 8×8 bitmap font covers ASCII 32-126 which handles these.

**Deferred:**
- CJK font support (needs TTF rendering)
- RTL text layout (Arabic, Hebrew)
- Pluralization rules
- Per-locale voice files (Phase 10)
- AI dialog locale parameter

---

## 4. Extended Configuration & Asset Types

### AssetType Additions

```rust
pub enum AssetType { Room, Dialog, Item, Texture, Audio, Script, Plugin, LocaleTable }
```

### ScanDirs Extension

```rust
pub struct ScanDirs {
    // ... existing 7 fields (project_root, rooms, dialogs, items, art, audio, scripts) ...
    pub plugins: PathBuf,
    pub locales: PathBuf,
}
```

Catalog scans:
- `plugins/*/data/rooms/` for `.ron` → Room
- `plugins/*/data/dialogs/` for `.toml` → Dialog
- `plugins/*/data/items/` for `.toml` → Item
- `plugins/*/assets/art/` for `.png` → Texture
- `plugins/*/assets/audio/` for `.ogg` → Audio
- `plugins/*/scripts/` for `.py` → Script
- `locales/` for `.toml` → LocaleTable

### ProjectConfig Additions

```rust
pub struct ProjectConfig {
    // ... existing fields ...
    #[serde(default)]
    pub localization: LocalizationConfig,
    #[serde(default)]
    pub plugins: PluginsConfig,
}

pub struct PluginsConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub strict_versions: bool,
}
```

### Extended Events

```
PluginLoaded { name: String, version: String },
PluginError { name: String, reason: String },
```

---

## 5. Game Loop Integration

### Startup Flow (updated)

1. CLI args → find project.toml → ProjectContext
2. Scan AssetCatalog (now includes plugins/ and locales/)
3. **Load plugins** → PluginRegistry discovers, validates, registers scripts and data
4. Load PlayerSettings
5. **Load StringTable** for active locale (player's choice or project default)
6. Merge ResolvedSettings
7. **Check for game.vpak** next to binary → if found, create VpakReader
8. Load rooms/dialogs/items (from vpak or filesystem)
9. Enter game loop

### New App Fields

```
plugin_registry: PluginRegistry,
string_table: Option<StringTable>,
vpak_reader: Option<VpakReader>,
```

### Dialog Text Display

Everywhere the game loop reads dialog node text, replace direct `node.text` access with `resolve_dialog_text(node, string_table)`.

### Locale Switching

Options menu language change → load new StringTable → replace `self.string_table`. All subsequent text lookups use the new table immediately.

### .vpak vs Loose Files

`read_project_file(relative_path)` checks vpak first, then filesystem. All `from_file()` loaders gain `from_bytes()` companions.

---

## 6. New Crate Dependencies

```toml
# Workspace additions:
virelai_plugin = { path = "crates/virelai_plugin" }

# crates/virelai_plugin/Cargo.toml
[dependencies]
virelai_core.workspace = true
serde.workspace = true
toml.workspace = true
log.workspace = true
```

No new external dependencies. VpakWriter/Reader use `zstd` (already in workspace) and `serde_json` (already in workspace).

---

## 7. File Structure

```
crates/
  virelai_plugin/
    Cargo.toml
    src/
      lib.rs
      manifest.rs          # PluginManifest, TOML parsing, version check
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
    dialog.rs              # Add text_key to DialogNode
  virelai_core/src/
    events.rs              # Add PluginLoaded, PluginError
src/
  main.rs                  # Add Build/Pack commands, plugin loading, locale loading, vpak support
test_project/
  plugins/
    example_plugin/
      plugin.toml
      scripts/example_plugin.py
  locales/
    en.toml
    fr.toml
```

---

## 8. Error Handling

| Failure | Response |
|---------|----------|
| Plugin manifest parse error | Log warning, skip plugin, continue |
| Plugin version incompatible | Log warning (or error if strict_versions), skip plugin |
| Circular plugin dependency | Log error, skip cycle participants, load remaining |
| Missing plugin dependency | Log warning, skip dependent plugin |
| .vpak corrupt / invalid magic | Log error, fall back to loose files |
| .vpak entry decompression failure | Log error for that entry, return error to caller |
| Missing string table for locale | Log warning, fall back to default locale |
| Missing translation key | Log warning, fall back to inline text |
| Build output directory not writable | Error, abort build |
| Engine binary not found for build target | Error with message explaining how to build first |

---

## 9. Testing Strategy

**Unit tests:**

`virelai_plugin`:
- Parse valid plugin.toml manifest
- Parse manifest with missing optional fields
- Version compatibility check (compatible, incompatible)
- Dependency resolution (linear, diamond, cycle detection)
- Discover plugins in directory

`virelai_asset` (vpak):
- VpakWriter: create archive, add entries, finalize
- VpakReader: open archive, read entry, list entries, missing entry returns None
- Round-trip: write entries → read them back, verify content matches

`virelai_project` (string_table):
- Load TOML string table
- Get existing key → returns translation
- Get missing key → returns None
- get_or with fallback
- Load from bytes (for vpak)

`virelai_dialog`:
- Parse dialog node with text_key
- Parse dialog node without text_key (backward compat)

**Integration (manual testing):**
- Create a plugin directory with scripts + data → plugin loads at startup
- Plugin script @on_event handler fires correctly
- `virelai build --target windows` creates build/ folder with .exe + .vpak
- `virelai pack` creates game.vpak
- Run engine next to game.vpak → loads from archive
- Create locales/en.toml + locales/fr.toml, set text_key on dialog nodes → French text displays
- Options menu language switch → text updates immediately
- `virelai check --locale fr` reports missing translations
