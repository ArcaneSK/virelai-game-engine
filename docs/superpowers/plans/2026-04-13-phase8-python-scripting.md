# Phase 8: Python Scripting — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add Python scripting with event subscriptions, engine API bindings, hot reload, debug console execution, and editor script management.

**Architecture:** New virelai_script crate with ScriptRuntime trait (PyO3 default, RustPython behind feature flag). Scripts subscribe to events via @on_event decorators. All mutations queued as ScriptActions, applied by the game loop. EventBus refactored for per-event dispatch interleaved with Python handlers. AssetCatalog refactored to ScanDirs struct.

**Tech Stack:** Rust 2021, `pyo3` 0.23 (CPython FFI), `rustpython-vm` 0.4 (optional), existing event bus and asset watcher.

---

## File Structure

```
crates/
  virelai_script/
    Cargo.toml
    src/
      lib.rs                    # Re-exports, feature-gated runtime selection
      runtime.rs                # ScriptRuntime trait, EventData
      actions.rs                # ScriptAction enum, ScriptDrawCommand
      api.rs                    # EngineContextSnapshot, FlagsAPI, InventoryAPI, etc.
      loader.rs                 # Script discovery, load order, reload lifecycle
      decorators.rs             # HandlerEntry, HandlerRegistry
      pyo3_runtime.rs           # PyO3Runtime (feature-gated)
      rustpython_runtime.rs     # RustPythonRuntime (feature-gated)
    tests/
      actions_test.rs           # ScriptAction construction tests
      api_test.rs               # EngineContextSnapshot + action queue tests
      decorators_test.rs        # HandlerRegistry tests
  virelai_core/src/
    events.rs                   # Add RoomEntered, RoomExited, dispatch_iter, dispatch_to_handlers
  virelai_scene/src/
    room.rs                     # Add script_hooks to HotspotDef
    hotspot.rs                  # Add script_hooks to Hotspot
  virelai_asset/src/
    catalog.rs                  # Add ScanDirs, Script AssetType, refactor scan/rescan
  virelai_project/src/
    config.rs                   # Add scripts path to PathsConfig
    context.rs                  # Add scripts_dir() accessor
  virelai_debug/src/
    commands.rs                 # Add "py" and "py exec" commands
  virelai_editor/src/
    panels/scripts_tab.rs       # New: Scripts editor tab
    panels/inspector.rs         # Add script_hooks field for hotspots
    panels/mod.rs               # Re-export scripts_tab
    state.rs                    # Add scripts tab state
  virelai_editor_bin/src/
    main.rs                     # Wire up Scripts tab
test_project/
  scripts/
    example.py                  # Example script demonstrating API
    tavern_logic.py             # Room enter handler, hotspot interact
src/
  main.rs                       # Script runtime init, event dispatch refactor, action application
```

---

### Task 1: Dependencies & Crate Setup

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Create: `crates/virelai_script/Cargo.toml`
- Create: `crates/virelai_script/src/lib.rs`
- Create: `crates/virelai_script/src/runtime.rs`
- Create: `crates/virelai_script/src/actions.rs`
- Create: `crates/virelai_script/src/api.rs`
- Create: `crates/virelai_script/src/loader.rs`
- Create: `crates/virelai_script/src/decorators.rs`
- Create: `crates/virelai_script/src/pyo3_runtime.rs`
- Create: `crates/virelai_script/src/rustpython_runtime.rs`

- [ ] **Step 1: Add virelai_script to workspace members and dependencies**

Add to root `Cargo.toml`:
```toml
# [workspace] members -- add after "crates/virelai_editor_bin":
"crates/virelai_script",

# [workspace.dependencies] -- add:
virelai_script = { path = "crates/virelai_script" }

# Root binary [dependencies] -- add:
virelai_script = { workspace = true }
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
]
```

- [ ] **Step 2: Create virelai_script crate**

```toml
# crates/virelai_script/Cargo.toml
[package]
name = "virelai_script"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
log.workspace = true

[features]
default = ["pyo3-runtime"]
pyo3-runtime = ["dep:pyo3"]
rustpython-runtime = ["dep:rustpython-vm"]

[dependencies.pyo3]
version = "0.23"
features = ["auto-initialize"]
optional = true

[dependencies.rustpython-vm]
version = "0.4"
optional = true

[dev-dependencies]
pretty_assertions.workspace = true
```

**NOTE:** Feature names use `pyo3-runtime` / `rustpython-runtime` (not bare `pyo3` / `rustpython`) to avoid colliding with the dependency crate names. Only one feature should be active at a time.

**NOTE:** PyO3 requires Python 3.8+ installed on the system. If `pyo3` fails to find Python during build, set the `PYO3_PYTHON` environment variable to the Python executable path (e.g. `PYO3_PYTHON=python3`). CI may need a Python setup step.

- [ ] **Step 3: Create stub module files**

```rust
// crates/virelai_script/src/lib.rs
pub mod actions;
pub mod api;
pub mod decorators;
pub mod loader;
pub mod runtime;

#[cfg(feature = "pyo3-runtime")]
pub mod pyo3_runtime;

#[cfg(feature = "rustpython-runtime")]
pub mod rustpython_runtime;
```

Create each stub file with minimal content to compile:
```rust
// crates/virelai_script/src/runtime.rs
// ScriptRuntime trait -- implemented in Task 9
```

```rust
// crates/virelai_script/src/actions.rs
// ScriptAction enum -- implemented in Task 5
```

```rust
// crates/virelai_script/src/api.rs
// EngineContextSnapshot and API structs -- implemented in Task 6
```

```rust
// crates/virelai_script/src/loader.rs
// Script discovery and loading -- implemented in Task 8
```

```rust
// crates/virelai_script/src/decorators.rs
// Handler registry -- implemented in Task 7
```

```rust
// crates/virelai_script/src/pyo3_runtime.rs
// PyO3Runtime -- implemented in Task 10
```

```rust
// crates/virelai_script/src/rustpython_runtime.rs
// RustPythonRuntime -- implemented in Task 11
```

- [ ] **Step 4: Verify workspace compiles with default features**

Run: `cargo check --workspace`
Expected: compiles with pyo3-runtime feature (requires Python installed). If Python is not available, temporarily remove `default = ["pyo3-runtime"]` and set `default = []` to verify the rest of the workspace compiles.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml crates/virelai_script/
git commit -m "feat: scaffold virelai_script crate with stub modules"
```

---

### Task 2: Extended Events (virelai_core)

**Files:**
- Modify: `crates/virelai_core/src/events.rs`

- [ ] **Step 1: Add RoomEntered and RoomExited to EngineEvent**

In `crates/virelai_core/src/events.rs`, add two new variants to the `EngineEvent` enum after `AssetReloaded`:

```rust
/// A room was entered (fired after new room is set up).
RoomEntered { room_id: String },
/// A room was exited (fired before transition begins).
RoomExited { room_id: String },
```

- [ ] **Step 2: Add Script to ReloadedAssetType**

Add `Script` variant to `ReloadedAssetType`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReloadedAssetType {
    Room,
    Dialog,
    Item,
    Script,
}
```

- [ ] **Step 3: Add dispatch_iter() method to EventBus**

Add this method to the `impl EventBus` block. It drains the queue and returns the events without dispatching them:

```rust
/// Drain the event queue, returning all pending events without dispatching.
/// The caller is responsible for dispatching each event via dispatch_to_handlers().
pub fn dispatch_iter(&mut self) -> Vec<EngineEvent> {
    self.queue.drain(..).collect()
}
```

- [ ] **Step 4: Add dispatch_to_handlers() method to EventBus**

Add this method. It runs all registered Rust handlers for a single event, respecting priority and consumption:

```rust
/// Dispatch a single event to all registered handlers (respecting priority and consumption).
pub fn dispatch_to_handlers(&mut self, event: &EngineEvent) {
    for handler in self.handlers.iter_mut() {
        let result = (handler.callback)(event);
        if result == EventResult::Consumed {
            break;
        }
    }
}
```

- [ ] **Step 5: Refactor existing dispatch() to use the new methods**

Replace the body of `dispatch()` so it delegates internally. This preserves backward compatibility for all existing call sites:

```rust
pub fn dispatch(&mut self) {
    let events = self.dispatch_iter();
    for event in &events {
        self.dispatch_to_handlers(event);
    }
}
```

This is functionally identical to the old implementation. The only difference is the intermediate `Vec` allocation, which is negligible.

- [ ] **Step 6: Write tests**

Add a `#[cfg(test)]` module at the bottom of `events.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_iter_drains_queue() {
        let mut bus = EventBus::new();
        bus.emit(EngineEvent::FlagChanged { key: "a".into(), value: true });
        bus.emit(EngineEvent::FlagChanged { key: "b".into(), value: false });
        let events = bus.dispatch_iter();
        assert_eq!(events.len(), 2);
        // Queue should be empty after drain
        let events2 = bus.dispatch_iter();
        assert_eq!(events2.len(), 0);
    }

    #[test]
    fn dispatch_to_handlers_runs_handlers() {
        let mut bus = EventBus::new();
        let fired = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let fired_clone = fired.clone();
        bus.subscribe(EventPriority::System, move |_event| {
            fired_clone.store(true, std::sync::atomic::Ordering::SeqCst);
            EventResult::Continue
        });
        let event = EngineEvent::FlagChanged { key: "test".into(), value: true };
        bus.dispatch_to_handlers(&event);
        assert!(fired.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[test]
    fn dispatch_to_handlers_respects_consumption() {
        let mut bus = EventBus::new();
        let second_fired = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let second_clone = second_fired.clone();
        bus.subscribe(EventPriority::System, |_| EventResult::Consumed);
        bus.subscribe(EventPriority::Plugin, move |_| {
            second_clone.store(true, std::sync::atomic::Ordering::SeqCst);
            EventResult::Continue
        });
        let event = EngineEvent::FlagChanged { key: "x".into(), value: true };
        bus.dispatch_to_handlers(&event);
        assert!(!second_fired.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[test]
    fn dispatch_backward_compat() {
        let mut bus = EventBus::new();
        let count = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let count_clone = count.clone();
        bus.subscribe(EventPriority::System, move |_| {
            count_clone.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            EventResult::Continue
        });
        bus.emit(EngineEvent::FlagChanged { key: "a".into(), value: true });
        bus.emit(EngineEvent::FlagChanged { key: "b".into(), value: false });
        bus.dispatch(); // old API still works
        assert_eq!(count.load(std::sync::atomic::Ordering::SeqCst), 2);
    }
}
```

- [ ] **Step 7: Verify and commit**

Run: `cargo test -p virelai_core`

```bash
git add crates/virelai_core/src/events.rs
git commit -m "feat: add RoomEntered/RoomExited events, dispatch_iter, dispatch_to_handlers to EventBus"
```

---

### Task 3: AssetCatalog ScanDirs Refactor (virelai_asset)

**Files:**
- Modify: `crates/virelai_asset/src/catalog.rs`
- Modify: `crates/virelai_asset/tests/catalog_test.rs`
- Modify: `src/main.rs` (two call sites: run_game scan, virelai check scan)

**This is a breaking change.** Every call site for `scan()` and `rescan()` must be updated.

**NOTE:** `virelai_editor_bin/src/main.rs` does NOT use `AssetCatalog` directly (confirmed by source inspection). The editor loads asset data through `EditorState` fields populated at startup, so no update is needed there. The only call sites requiring changes are the two in `src/main.rs` (run_game scan and virelai check scan).

- [ ] **Step 1: Add Script to AssetType**

In `crates/virelai_asset/src/catalog.rs`, add `Script` to the `AssetType` enum:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetType {
    Room,
    Dialog,
    Item,
    Texture,
    Audio,
    Script,
}
```

- [ ] **Step 2: Define the ScanDirs struct**

Add above `AssetCatalog`:

```rust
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
}
```

- [ ] **Step 3: Refactor scan() to accept &ScanDirs**

Replace the current `scan()` signature and body:

```rust
/// Scan project directories and classify files by extension and location.
pub fn scan(dirs: &ScanDirs) -> Self {
    let mut entries = Vec::new();
    Self::scan_dir(&dirs.project_root, &dirs.rooms, "ron", AssetType::Room, &mut entries);
    Self::scan_dir(&dirs.project_root, &dirs.dialogs, "toml", AssetType::Dialog, &mut entries);
    Self::scan_dir(&dirs.project_root, &dirs.items, "toml", AssetType::Item, &mut entries);
    Self::scan_dir(&dirs.project_root, &dirs.art, "png", AssetType::Texture, &mut entries);
    Self::scan_dir(&dirs.project_root, &dirs.audio, "ogg", AssetType::Audio, &mut entries);
    Self::scan_dir(&dirs.project_root, &dirs.scripts, "py", AssetType::Script, &mut entries);
    Self { entries }
}
```

- [ ] **Step 4: Refactor rescan() to accept &ScanDirs**

Replace the current `rescan()` signature and body:

```rust
/// Re-scan directories to pick up new/removed files.
pub fn rescan(&mut self, dirs: &ScanDirs) {
    self.entries.clear();
    Self::scan_dir(&dirs.project_root, &dirs.rooms, "ron", AssetType::Room, &mut self.entries);
    Self::scan_dir(&dirs.project_root, &dirs.dialogs, "toml", AssetType::Dialog, &mut self.entries);
    Self::scan_dir(&dirs.project_root, &dirs.items, "toml", AssetType::Item, &mut self.entries);
    Self::scan_dir(&dirs.project_root, &dirs.art, "png", AssetType::Texture, &mut self.entries);
    Self::scan_dir(&dirs.project_root, &dirs.audio, "ogg", AssetType::Audio, &mut self.entries);
    Self::scan_dir(&dirs.project_root, &dirs.scripts, "py", AssetType::Script, &mut self.entries);
}
```

- [ ] **Step 5: Update call site in src/main.rs — run_game scan (around line 3129)**

Replace the 6-arg `AssetCatalog::scan(...)` with:

```rust
use virelai_asset::catalog::ScanDirs;

let scan_dirs = ScanDirs {
    project_root: ctx.root().to_path_buf(),
    rooms: ctx.rooms_dir(),
    dialogs: ctx.dialogs_dir(),
    items: ctx.items_dir(),
    art: ctx.art_dir(),
    audio: ctx.audio_dir(),
    scripts: ctx.scripts_dir(),
};
let catalog = AssetCatalog::scan(&scan_dirs);
```

Keep `scan_dirs` alive for later use with `rescan()` if it exists in the game loop.

- [ ] **Step 6: Update call site in src/main.rs — virelai check (around line 3210)**

Same pattern as Step 5, build a `ScanDirs` struct and pass to `AssetCatalog::scan(&scan_dirs)`.

- [ ] **Step 7: Update catalog tests**

In `crates/virelai_asset/tests/catalog_test.rs`, update all `AssetCatalog::scan(...)` and `catalog.rescan(...)` calls to use `ScanDirs`. The test helper `setup_test_project` creates a temp directory — build `ScanDirs` from it:

```rust
use virelai_asset::catalog::ScanDirs;

fn make_scan_dirs(root: &Path) -> ScanDirs {
    ScanDirs {
        project_root: root.to_path_buf(),
        rooms: root.join("data/rooms"),
        dialogs: root.join("dialogs"),
        items: root.join("data/items"),
        art: root.join("art"),
        audio: root.join("audio"),
        scripts: root.join("scripts"),
    }
}
```

Replace all `AssetCatalog::scan(root, rooms_dir, dialogs_dir, ...)` with `AssetCatalog::scan(&make_scan_dirs(&root))`. Same for `catalog.rescan(...)`.

- [ ] **Step 8: Add test for Script asset type**

Add a new test to `catalog_test.rs`:

```rust
#[test]
fn scan_finds_python_scripts() {
    let root = setup_test_project("scripts_scan");
    let scripts_dir = root.join("scripts");
    fs::create_dir_all(&scripts_dir).unwrap();
    fs::write(scripts_dir.join("door_handler.py"), "# test script").unwrap();
    fs::write(scripts_dir.join("tavern_logic.py"), "# test script").unwrap();

    let dirs = make_scan_dirs(&root);
    let catalog = AssetCatalog::scan(&dirs);
    let scripts = catalog.list(AssetType::Script);
    assert_eq!(scripts.len(), 2);
    assert!(scripts.iter().any(|e| e.relative_path.contains("door_handler.py")));
}
```

- [ ] **Step 9: Verify and commit**

Run: `cargo test -p virelai_asset` and `cargo check --workspace`

```bash
git add crates/virelai_asset/src/catalog.rs crates/virelai_asset/tests/catalog_test.rs src/main.rs
git commit -m "refactor: AssetCatalog scan/rescan to ScanDirs struct, add Script asset type"
```

---

### Task 4: HotspotDef & PathsConfig Extensions

**Files:**
- Modify: `crates/virelai_scene/src/room.rs`
- Modify: `crates/virelai_scene/src/hotspot.rs`
- Modify: `crates/virelai_project/src/config.rs`
- Modify: `crates/virelai_project/src/context.rs`

- [ ] **Step 1: Add script_hooks to HotspotDef**

In `crates/virelai_scene/src/room.rs`, add to the `HotspotDef` struct after the `interactable_when` field:

```rust
#[serde(default)]
pub script_hooks: Option<String>,
```

This is backward compatible via `#[serde(default)]`. Existing RON files without this field will parse to `None`.

- [ ] **Step 2: Add script_hooks to Hotspot runtime struct**

In `crates/virelai_scene/src/hotspot.rs`, add to the `Hotspot` struct:

```rust
pub script_hooks: Option<String>,
```

Update any code that constructs `Hotspot` from `HotspotDef` to pass through the `script_hooks` field. The construction site is in `src/main.rs`, in the `map(|hd| Hotspot { ... })` block where `HotspotDef` values are mapped into runtime `Hotspot` structs. Add this line alongside the other field mappings:

```rust
script_hooks: hd.script_hooks.clone(),
```

- [ ] **Step 3: Add scripts path to PathsConfig**

In `crates/virelai_project/src/config.rs`, add to `PathsConfig`:

```rust
#[serde(default = "default_scripts_path")]
pub scripts: String,
```

Add the default function:

```rust
fn default_scripts_path() -> String { "scripts".to_string() }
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
        }
    }
}
```

- [ ] **Step 4: Add scripts_dir() to ProjectContext**

In `crates/virelai_project/src/context.rs`, add to the `impl ProjectContext` block, after `audio_dir()`:

```rust
pub fn scripts_dir(&self) -> PathBuf {
    self.root.join(&self.config.paths.scripts)
}
```

- [ ] **Step 5: Verify existing RON files still parse**

Run: `cargo test -p virelai_scene` and `cargo test -p virelai_project`

The RON files in `test_project/data/rooms/` should still parse because `script_hooks` has `#[serde(default)]`.

- [ ] **Step 6: Commit**

```bash
git add crates/virelai_scene/src/room.rs crates/virelai_scene/src/hotspot.rs \
    crates/virelai_project/src/config.rs crates/virelai_project/src/context.rs
git commit -m "feat: add script_hooks to HotspotDef, scripts path to PathsConfig"
```

---

### Task 5: ScriptAction Enum (TDD) — virelai_script

**Files:**
- Modify: `crates/virelai_script/src/actions.rs`
- Create: `crates/virelai_script/tests/actions_test.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_script/tests/actions_test.rs`:

```rust
use virelai_script::actions::{ScriptAction, ScriptDrawCommand};

#[test]
fn construct_set_flag_action() {
    let action = ScriptAction::SetFlag { key: "has_key".into(), value: true };
    if let ScriptAction::SetFlag { key, value } = &action {
        assert_eq!(key, "has_key");
        assert_eq!(*value, true);
    } else {
        panic!("Expected SetFlag");
    }
}

#[test]
fn construct_all_action_variants() {
    // Verify every variant can be constructed without panic
    let actions: Vec<ScriptAction> = vec![
        ScriptAction::SetFlag { key: "k".into(), value: true },
        ScriptAction::AddItem { item_id: "sword".into() },
        ScriptAction::RemoveItem { item_id: "sword".into() },
        ScriptAction::StartDialog { character_id: "npc".into(), start_node: "greeting".into() },
        ScriptAction::GoToRoom { room_id: "hall".into() },
        ScriptAction::SetPlayerPosition { x: 100.0, y: 200.0 },
        ScriptAction::WalkPlayerTo { x: 300.0, y: 400.0 },
        ScriptAction::SetCameraPosition { x: 0.0, y: 0.0 },
        ScriptAction::SetCameraFollowSpeed { speed: 5.0 },
        ScriptAction::PlayMusic { path: "audio/theme.ogg".into() },
        ScriptAction::StopMusic,
        ScriptAction::SetAnimationState { state_name: "walk_right".into() },
        ScriptAction::DrawText {
            text: "Hello".into(), x: 10.0, y: 20.0, scale: 1.0, color: (255, 255, 255, 255),
        },
        ScriptAction::DrawRect { x: 0.0, y: 0.0, w: 100.0, h: 50.0, color: (0, 0, 0, 128) },
        ScriptAction::ClearDrawing,
        ScriptAction::Log { message: "test".into() },
    ];
    assert_eq!(actions.len(), 16);
}

#[test]
fn script_draw_command_variants() {
    let cmds: Vec<ScriptDrawCommand> = vec![
        ScriptDrawCommand::Text {
            text: "hello".into(), x: 10.0, y: 20.0, scale: 1.0, color: (255, 255, 255, 255),
        },
        ScriptDrawCommand::Rect {
            x: 0.0, y: 0.0, w: 50.0, h: 50.0, color: (128, 128, 128, 200),
        },
    ];
    assert_eq!(cmds.len(), 2);
}
```

- [ ] **Step 2: Implement ScriptAction and ScriptDrawCommand**

Replace `crates/virelai_script/src/actions.rs`:

```rust
/// Actions queued by Python scripts for the game loop to apply.
#[derive(Debug, Clone)]
pub enum ScriptAction {
    // Flags
    SetFlag { key: String, value: bool },

    // Inventory
    AddItem { item_id: String },
    RemoveItem { item_id: String },

    // Dialog
    StartDialog { character_id: String, start_node: String },

    // Scene
    GoToRoom { room_id: String },

    // Player
    SetPlayerPosition { x: f32, y: f32 },
    WalkPlayerTo { x: f32, y: f32 },

    // Camera
    SetCameraPosition { x: f32, y: f32 },
    SetCameraFollowSpeed { speed: f32 },

    // Audio
    PlayMusic { path: String },
    StopMusic,

    // Animation
    SetAnimationState { state_name: String },

    // Drawing
    DrawText { text: String, x: f32, y: f32, scale: f32, color: (u8, u8, u8, u8) },
    DrawRect { x: f32, y: f32, w: f32, h: f32, color: (u8, u8, u8, u8) },
    ClearDrawing,

    // Logging
    Log { message: String },
}

/// Persistent draw commands rendered at depth 890 each frame until cleared.
#[derive(Debug, Clone)]
pub enum ScriptDrawCommand {
    Text { text: String, x: f32, y: f32, scale: f32, color: (u8, u8, u8, u8) },
    Rect { x: f32, y: f32, w: f32, h: f32, color: (u8, u8, u8, u8) },
}
```

- [ ] **Step 3: Verify and commit**

Run: `cargo test -p virelai_script`

```bash
git add crates/virelai_script/src/actions.rs crates/virelai_script/tests/actions_test.rs
git commit -m "feat: ScriptAction enum and ScriptDrawCommand with tests"
```

---

### Task 6: EngineContextSnapshot & API Structs (TDD) — virelai_script

**Files:**
- Modify: `crates/virelai_script/src/api.rs`
- Create: `crates/virelai_script/tests/api_test.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_script/tests/api_test.rs`:

```rust
use virelai_script::api::EngineContextSnapshot;
use virelai_script::actions::ScriptAction;

#[test]
fn snapshot_flags_read() {
    let snap = EngineContextSnapshot {
        flags: vec![("has_key".into(), true), ("door_open".into(), false)],
        inventory: vec!["sword".into()],
        dialog_active: false,
        dialog_node: None,
        current_room: "tavern".into(),
        hotspots: vec![("door".into(), "Wooden Door".into())],
        camera_position: (0.0, 0.0),
        animation_state: "idle".into(),
        player_position: (100.0, 200.0),
    };
    assert_eq!(snap.get_flag("has_key"), Some(true));
    assert_eq!(snap.get_flag("unknown"), None);
}

#[test]
fn snapshot_inventory_read() {
    let snap = EngineContextSnapshot {
        flags: vec![],
        inventory: vec!["sword".into(), "shield".into()],
        dialog_active: false,
        dialog_node: None,
        current_room: "tavern".into(),
        hotspots: vec![],
        camera_position: (0.0, 0.0),
        animation_state: "idle".into(),
        player_position: (100.0, 200.0),
    };
    assert!(snap.has_item("sword"));
    assert!(!snap.has_item("potion"));
    assert_eq!(snap.inventory.len(), 2);
}

#[test]
fn action_buffer_collects_writes() {
    let mut buffer: Vec<ScriptAction> = Vec::new();
    buffer.push(ScriptAction::SetFlag { key: "test".into(), value: true });
    buffer.push(ScriptAction::AddItem { item_id: "key".into() });
    assert_eq!(buffer.len(), 2);
}
```

- [ ] **Step 2: Implement EngineContextSnapshot**

Replace `crates/virelai_script/src/api.rs`:

```rust
use std::collections::HashMap;

/// Snapshot of engine state captured before event dispatch.
/// Read-only -- scripts read from here, writes go to the action buffer.
#[derive(Debug, Clone)]
pub struct EngineContextSnapshot {
    pub flags: Vec<(String, bool)>,
    pub inventory: Vec<String>,
    pub dialog_active: bool,
    pub dialog_node: Option<DialogNodeSnapshot>,
    pub current_room: String,
    pub hotspots: Vec<(String, String)>,  // (id, display_name)
    pub camera_position: (f32, f32),
    pub animation_state: String,
    pub player_position: (f32, f32),
}

/// Snapshot of the current dialog node for script reads.
#[derive(Debug, Clone)]
pub struct DialogNodeSnapshot {
    pub node_id: String,
    pub text: String,
}

impl EngineContextSnapshot {
    /// Get a flag value by name.
    pub fn get_flag(&self, name: &str) -> Option<bool> {
        self.flags.iter().find(|(k, _)| k == name).map(|(_, v)| *v)
    }

    /// Check if an item is in inventory.
    pub fn has_item(&self, item_id: &str) -> bool {
        self.inventory.iter().any(|i| i == item_id)
    }

    /// Get all flags as a HashMap (for Python dict conversion).
    pub fn flags_map(&self) -> HashMap<String, bool> {
        self.flags.iter().cloned().collect()
    }

    /// Get hotspot display name by ID.
    pub fn get_hotspot(&self, hotspot_id: &str) -> Option<&str> {
        self.hotspots.iter()
            .find(|(id, _)| id == hotspot_id)
            .map(|(_, name)| name.as_str())
    }

    /// Get all hotspot IDs.
    pub fn hotspot_names(&self) -> Vec<String> {
        self.hotspots.iter().map(|(id, _)| id.clone()).collect()
    }
}
```

- [ ] **Step 3: Verify and commit**

Run: `cargo test -p virelai_script`

```bash
git add crates/virelai_script/src/api.rs crates/virelai_script/tests/api_test.rs
git commit -m "feat: EngineContextSnapshot with read accessors"
```

---

### Task 7: Handler Registry (TDD) — virelai_script

**Files:**
- Modify: `crates/virelai_script/src/decorators.rs`
- Create: `crates/virelai_script/tests/decorators_test.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_script/tests/decorators_test.rs`:

```rust
use virelai_script::decorators::HandlerRegistry;

#[test]
fn register_and_list_handlers() {
    let mut reg = HandlerRegistry::new();
    reg.register("hotspot.interact", "scripts/door.py", "handle_door");
    reg.register("room.enter", "scripts/tavern.py", "on_enter");
    let handlers = reg.list_handlers();
    assert_eq!(handlers.len(), 2);
}

#[test]
fn multiple_handlers_same_event() {
    let mut reg = HandlerRegistry::new();
    reg.register("hotspot.interact", "scripts/door.py", "handle_door");
    reg.register("hotspot.interact", "scripts/chest.py", "handle_chest");
    let handlers = reg.handlers_for("hotspot.interact");
    assert_eq!(handlers.len(), 2);
}

#[test]
fn unregister_by_script() {
    let mut reg = HandlerRegistry::new();
    reg.register("hotspot.interact", "scripts/door.py", "handle_door");
    reg.register("room.enter", "scripts/door.py", "on_enter");
    reg.register("room.enter", "scripts/tavern.py", "on_tavern");
    let removed = reg.unregister_by_script("scripts/door.py");
    assert_eq!(removed, 2);
    assert_eq!(reg.handlers_for("hotspot.interact").len(), 0);
    assert_eq!(reg.handlers_for("room.enter").len(), 1);
}

#[test]
fn handler_count_for_script() {
    let mut reg = HandlerRegistry::new();
    reg.register("hotspot.interact", "scripts/door.py", "h1");
    reg.register("room.enter", "scripts/door.py", "h2");
    reg.register("room.enter", "scripts/tavern.py", "h3");
    assert_eq!(reg.handler_count_for_script("scripts/door.py"), 2);
    assert_eq!(reg.handler_count_for_script("scripts/tavern.py"), 1);
    assert_eq!(reg.handler_count_for_script("scripts/unknown.py"), 0);
}
```

- [ ] **Step 2: Implement HandlerRegistry**

Replace `crates/virelai_script/src/decorators.rs`:

```rust
use std::collections::HashMap;

/// A registered event handler from a Python script.
#[derive(Debug, Clone)]
pub struct HandlerEntry {
    /// Source script file (for hot reload tracking).
    pub script_path: String,
    /// Python function name (for debugging/display).
    pub handler_name: String,
}

/// Registry of Python event handlers, keyed by event name.
pub struct HandlerRegistry {
    handlers: HashMap<String, Vec<HandlerEntry>>,
}

impl HandlerRegistry {
    pub fn new() -> Self {
        Self { handlers: HashMap::new() }
    }

    /// Register a handler for an event.
    pub fn register(&mut self, event_name: &str, script_path: &str, handler_name: &str) {
        self.handlers
            .entry(event_name.to_string())
            .or_default()
            .push(HandlerEntry {
                script_path: script_path.to_string(),
                handler_name: handler_name.to_string(),
            });
    }

    /// Remove all handlers registered by a specific script. Returns count removed.
    pub fn unregister_by_script(&mut self, script_path: &str) -> usize {
        let mut removed = 0;
        for handlers in self.handlers.values_mut() {
            let before = handlers.len();
            handlers.retain(|h| h.script_path != script_path);
            removed += before - handlers.len();
        }
        // Remove empty event keys
        self.handlers.retain(|_, v| !v.is_empty());
        removed
    }

    /// Get all handlers for a specific event.
    pub fn handlers_for(&self, event_name: &str) -> &[HandlerEntry] {
        self.handlers.get(event_name).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// List all registered handlers as (event_name, script_path, handler_name) tuples.
    pub fn list_handlers(&self) -> Vec<(String, String, String)> {
        let mut result = Vec::new();
        for (event, handlers) in &self.handlers {
            for h in handlers {
                result.push((event.clone(), h.script_path.clone(), h.handler_name.clone()));
            }
        }
        result
    }

    /// Count handlers registered by a specific script.
    pub fn handler_count_for_script(&self, script_path: &str) -> usize {
        self.handlers.values()
            .flat_map(|v| v.iter())
            .filter(|h| h.script_path == script_path)
            .count()
    }
}

impl Default for HandlerRegistry {
    fn default() -> Self {
        Self::new()
    }
}
```

- [ ] **Step 3: Verify and commit**

Run: `cargo test -p virelai_script`

```bash
git add crates/virelai_script/src/decorators.rs crates/virelai_script/tests/decorators_test.rs
git commit -m "feat: HandlerRegistry with register, unregister, list, count"
```

---

### Task 8: Script Loader — virelai_script

**Files:**
- Modify: `crates/virelai_script/src/loader.rs`

- [ ] **Step 1: Implement discover_scripts**

Replace `crates/virelai_script/src/loader.rs`:

```rust
use std::path::{Path, PathBuf};

/// Discover all .py scripts in the given directory, sorted alphabetically.
pub fn discover_scripts(scripts_dir: &Path) -> Vec<PathBuf> {
    if !scripts_dir.is_dir() {
        log::warn!("Scripts directory does not exist: {}", scripts_dir.display());
        return Vec::new();
    }
    let mut scripts = Vec::new();
    collect_py_files(scripts_dir, &mut scripts);
    scripts.sort();
    scripts
}

fn collect_py_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let read_dir = match std::fs::read_dir(dir) {
        Ok(d) => d,
        Err(e) => {
            log::warn!("Failed to read scripts directory {}: {}", dir.display(), e);
            return;
        }
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_py_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("py") {
            out.push(path);
        }
    }
}
```

- [ ] **Step 2: Add tests**

Add `#[cfg(test)]` module to `loader.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn discover_scripts_finds_py_files() {
        let dir = std::env::temp_dir().join("virelai_loader_test_discover");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("b_handler.py"), "# b").unwrap();
        fs::write(dir.join("a_handler.py"), "# a").unwrap();
        fs::write(dir.join("readme.txt"), "not a script").unwrap();

        let scripts = discover_scripts(&dir);
        assert_eq!(scripts.len(), 2);
        // Alphabetical order
        assert!(scripts[0].to_string_lossy().contains("a_handler"));
        assert!(scripts[1].to_string_lossy().contains("b_handler"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn discover_scripts_missing_dir() {
        let scripts = discover_scripts(Path::new("/nonexistent/scripts"));
        assert!(scripts.is_empty());
    }
}
```

- [ ] **Step 3: Verify and commit**

Run: `cargo test -p virelai_script`

```bash
git add crates/virelai_script/src/loader.rs
git commit -m "feat: script discovery with alphabetical load order"
```

---

### Task 9: ScriptRuntime Trait — virelai_script

**Files:**
- Modify: `crates/virelai_script/src/runtime.rs`

- [ ] **Step 1: Define the trait and EventData**

Replace `crates/virelai_script/src/runtime.rs`:

```rust
use std::collections::HashMap;
use std::path::Path;

use crate::actions::ScriptAction;

/// Data passed to Python handlers for each event.
/// Fields match the EngineEvent variant — accessing a field that doesn't
/// exist for this event type returns None.
#[derive(Debug, Clone, Default)]
pub struct EventData {
    pub event_name: String,
    pub fields: HashMap<String, EventValue>,
}

/// Value types that can appear in event data.
#[derive(Debug, Clone)]
pub enum EventValue {
    String(String),
    Bool(bool),
    Int(i64),
    Float(f64),
}

impl EventData {
    pub fn new(event_name: &str) -> Self {
        Self {
            event_name: event_name.to_string(),
            fields: HashMap::new(),
        }
    }

    pub fn with_string(mut self, key: &str, value: &str) -> Self {
        self.fields.insert(key.to_string(), EventValue::String(value.to_string()));
        self
    }

    pub fn with_bool(mut self, key: &str, value: bool) -> Self {
        self.fields.insert(key.to_string(), EventValue::Bool(value));
        self
    }

    pub fn with_int(mut self, key: &str, value: i64) -> Self {
        self.fields.insert(key.to_string(), EventValue::Int(value));
        self
    }
}

/// Trait for Python runtime implementations.
/// PyO3Runtime (CPython) and RustPythonRuntime both implement this.
pub trait ScriptRuntime: Send {
    /// Load a Python script file. Executes the file, registering any @on_event handlers.
    fn load_script(&mut self, path: &Path) -> Result<(), String>;

    /// Reload a script: unregister old handlers, re-execute file, register new handlers.
    /// On failure (syntax error), keeps previous handlers and returns Err.
    fn reload_script(&mut self, path: &Path) -> Result<(), String>;

    /// Dispatch an event to all registered Python handlers.
    /// Returns the ScriptActions collected from all handler executions.
    /// If a handler throws an exception, its pending actions are discarded.
    fn dispatch_event(&mut self, event_name: &str, event_data: &EventData) -> Vec<ScriptAction>;

    /// Evaluate a Python expression/statement. Returns the string repr of the result.
    /// Used by the debug console `py` command.
    fn evaluate(&mut self, code: &str) -> Result<String, String>;

    /// Execute Python code AND drain the action buffer, returning any queued actions.
    /// Used by the debug console `py exec` command so that mutations are applied.
    fn execute(&mut self, code: &str) -> Result<Vec<ScriptAction>, String>;

    /// List all registered handlers as (event_name, script_path) pairs.
    fn registered_handlers(&self) -> Vec<(String, String)>;
}
```

- [ ] **Step 2: Add EngineEvent to EventData conversion helper**

Add a free function that converts `EngineEvent` to `EventData`. This lives in `runtime.rs` because it bridges the core events to the script layer:

```rust
use virelai_core::events::EngineEvent;

/// Convert an EngineEvent to the event name string and EventData for Python dispatch.
pub fn event_to_data(event: &EngineEvent) -> Option<(String, EventData)> {
    match event {
        EngineEvent::HotspotInteracted { hotspot_id } => Some((
            "hotspot.interact".into(),
            EventData::new("hotspot.interact").with_string("hotspot_id", hotspot_id),
        )),
        EngineEvent::DialogStarted { character_id } => Some((
            "dialog.start".into(),
            EventData::new("dialog.start").with_string("character_id", character_id),
        )),
        EngineEvent::DialogEnded { character_id } => Some((
            "dialog.end".into(),
            EventData::new("dialog.end").with_string("character_id", character_id),
        )),
        EngineEvent::DialogChoiceSelected { choice_index } => Some((
            "dialog.choice".into(),
            EventData::new("dialog.choice").with_int("choice_index", *choice_index as i64),
        )),
        EngineEvent::DialogNodeReached { node_id, text } => Some((
            "dialog.node".into(),
            EventData::new("dialog.node")
                .with_string("node_id", node_id)
                .with_string("text", text),
        )),
        EngineEvent::ItemPickedUp { item_id } => Some((
            "item.pickup".into(),
            EventData::new("item.pickup").with_string("item_id", item_id),
        )),
        EngineEvent::ItemRemoved { item_id } => Some((
            "item.remove".into(),
            EventData::new("item.remove").with_string("item_id", item_id),
        )),
        EngineEvent::ItemUsedOnHotspot { item_id, hotspot_id } => Some((
            "item.use".into(),
            EventData::new("item.use")
                .with_string("item_id", item_id)
                .with_string("hotspot_id", hotspot_id),
        )),
        EngineEvent::FlagChanged { key, value } => Some((
            "flag.changed".into(),
            EventData::new("flag.changed")
                .with_string("key", key)
                .with_bool("value", *value),
        )),
        EngineEvent::VerbChanged { verb } => Some((
            "verb.changed".into(),
            EventData::new("verb.changed").with_string("verb", &verb.to_string()),
        )),
        EngineEvent::RoomEntered { room_id } => Some((
            "room.enter".into(),
            EventData::new("room.enter").with_string("room_id", room_id),
        )),
        EngineEvent::RoomExited { room_id } => Some((
            "room.exit".into(),
            EventData::new("room.exit").with_string("room_id", room_id),
        )),
        EngineEvent::AssetReloaded { path, asset_type } => Some((
            "asset.reloaded".into(),
            EventData::new("asset.reloaded")
                .with_string("path", path)
                .with_string("asset_type", &format!("{:?}", asset_type)),
        )),
        // Events not exposed to scripts — listed explicitly so the compiler
        // warns when new EngineEvent variants are added.
        EngineEvent::AIGenerationStarted { .. } => None,
        EngineEvent::AIGenerationFailed { .. } => None,
        EngineEvent::Shutdown => None,
        EngineEvent::Custom { .. } => None,
    }
}
```

- [ ] **Step 3: Verify and commit**

Run: `cargo check -p virelai_script`

```bash
git add crates/virelai_script/src/runtime.rs
git commit -m "feat: ScriptRuntime trait, EventData, event_to_data conversion"
```

---

### Task 10: PyO3 Runtime Implementation — virelai_script

**Files:**
- Modify: `crates/virelai_script/src/pyo3_runtime.rs`

**This is the most complex task.** It involves embedding Python via PyO3, creating Python modules, running `.py` files, capturing decorated functions, calling Python functions with event data, and catching exceptions at the FFI boundary.

**Prerequisites:** Python 3.8+ must be installed. If `pyo3` fails to find Python, set `PYO3_PYTHON` env var.

- [ ] **Step 1: Implement PyO3Runtime struct**

Replace `crates/virelai_script/src/pyo3_runtime.rs`. The implementation pattern:

```rust
use std::path::Path;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyModule};

use crate::actions::ScriptAction;
use crate::decorators::HandlerRegistry;
use crate::runtime::{EventData, EventValue, ScriptRuntime};

/// PyO3-backed ScriptRuntime using CPython.
pub struct PyO3Runtime {
    registry: HandlerRegistry,
    /// Map of script_path -> list of (event_name, PyObject function reference)
    py_handlers: Vec<PyHandlerEntry>,
}

struct PyHandlerEntry {
    event_name: String,
    script_path: String,
    handler_name: String,
    callback: PyObject,
}
```

Key implementation details the implementer must handle:

1. **Initialization:** `PyO3Runtime::new()` calls `pyo3::prepare_freethreaded_python()` (if needed) and sets up the `virelai` Python module with `ctx` and `on_event`.

2. **The `virelai` Python module:** Exposed via `PyModule::new()`. Contains:
   - `on_event(event_name)` — returns a decorator function that registers the handler
   - `ctx` — an object with sub-APIs (flags, inventory, dialog, scene, camera, audio, animation, player, draw, log)

3. **load_script:** Uses `Python::with_gil(|py| { ... })`. Reads the file, executes via `py.run()` or `PyModule::from_code()`. During execution, `@on_event` decorators fire and register handlers.

4. **dispatch_event:** For each registered handler matching the event name:
   - Build a Python dict from `EventData` fields
   - Use `std::cell::RefCell<Vec<ScriptAction>>` as thread-local action buffer
   - Call the Python function with the event dict
   - Drain the action buffer
   - If the call threw an exception, discard that handler's actions, log the traceback, continue to next handler

5. **evaluate:** `Python::with_gil(|py| py.eval(code, None, None))` — return string repr of result.

6. **Thread-local action buffer and snapshot pattern:** Two thread-locals provide the bridge between the PyO3 API structs and the runtime. The `ACTION_BUFFER` collects write actions; the `SNAPSHOT` provides read-only engine state.

   ```rust
   use pyo3::prelude::*;
   use crate::actions::ScriptAction;
   use crate::api::EngineContextSnapshot;
   use std::cell::RefCell;
   use std::collections::HashMap;

   thread_local! {
       pub(crate) static ACTION_BUFFER: RefCell<Vec<ScriptAction>> = RefCell::new(Vec::new());
       pub(crate) static SNAPSHOT: RefCell<Option<EngineContextSnapshot>> = RefCell::new(None);
   }
   ```

   **Complete FlagsAPI example** showing the full PyO3 pattern (all other API structs follow this same pattern -- read from SNAPSHOT, write to ACTION_BUFFER):

   ```rust
   #[pyclass]
   pub struct FlagsAPI;

   #[pymethods]
   impl FlagsAPI {
       fn get(&self, name: &str) -> bool {
           SNAPSHOT.with(|s| {
               s.borrow().as_ref()
                   .and_then(|snap| snap.flags.get(name).copied())
                   .unwrap_or(false)
           })
       }

       fn set(&self, name: &str, value: bool) {
           ACTION_BUFFER.with(|buf| {
               buf.borrow_mut().push(ScriptAction::SetFlag {
                   key: name.to_string(),
                   value,
               });
           });
       }

       fn all(&self) -> HashMap<String, bool> {
           SNAPSHOT.with(|s| {
               s.borrow().as_ref()
                   .map(|snap| snap.flags.clone())
                   .unwrap_or_default()
           })
       }
   }
   ```

   **NOTE:** All other API structs (InventoryAPI, DialogAPI, SceneAPI, CameraAPI, AudioAPI, AnimationAPI, PlayerAPI, DrawAPI) follow this identical pattern: reads go through `SNAPSHOT`, writes push to `ACTION_BUFFER`.

   **dispatch_event** sets the snapshot before calling handlers and clears it after:

   ```rust
   fn dispatch_event(&mut self, event_name: &str, event_data: &EventData) -> Vec<ScriptAction> {
       // Set snapshot for API access
       SNAPSHOT.with(|s| *s.borrow_mut() = Some(self.current_snapshot.clone()));
       // Clear action buffer
       ACTION_BUFFER.with(|b| b.borrow_mut().clear());

       // Call Python handlers...

       // Collect actions
       let actions = ACTION_BUFFER.with(|b| b.borrow_mut().drain(..).collect());
       // Clear snapshot
       SNAPSHOT.with(|s| *s.borrow_mut() = None);
       actions
   }
   ```

7. **Error handling:** All Python calls wrapped in `Python::with_gil`. Catch `PyErr` at every boundary, convert to `Result<_, String>`. Never let a Python exception propagate past the FFI.

8. **reload_script:** Remove all `PyHandlerEntry` with matching `script_path`, unregister from `HandlerRegistry`, then call `load_script` again. On failure, log error and return `Err`.

- [ ] **Step 2: Integration test (requires Python)**

Create `crates/virelai_script/tests/pyo3_integration_test.rs`:

```rust
//! Integration test for PyO3 runtime. Requires Python 3.8+ installed.
#![cfg(feature = "pyo3-runtime")]

use std::fs;
use virelai_script::pyo3_runtime::PyO3Runtime;
use virelai_script::runtime::{EventData, ScriptRuntime};

#[test]
fn load_and_dispatch_script() {
    let dir = std::env::temp_dir().join("virelai_pyo3_test");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let script = dir.join("test_handler.py");
    fs::write(&script, r#"
from virelai import ctx, on_event

@on_event("room.enter")
def on_enter(event):
    ctx.log("entered: " + str(event.get("room_id", "unknown")))
"#).unwrap();

    let mut runtime = PyO3Runtime::new().expect("Failed to init PyO3");
    runtime.load_script(&script).expect("Failed to load script");

    let handlers = runtime.registered_handlers();
    assert_eq!(handlers.len(), 1);
    assert_eq!(handlers[0].0, "room.enter");

    let data = EventData::new("room.enter").with_string("room_id", "tavern");
    let actions = runtime.dispatch_event("room.enter", &data);
    assert!(!actions.is_empty()); // Should have at least the Log action

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn evaluate_expression() {
    let mut runtime = PyO3Runtime::new().expect("Failed to init PyO3");
    let result = runtime.evaluate("2 + 3").unwrap();
    assert_eq!(result, "5");
}

#[test]
fn syntax_error_in_script_returns_err() {
    let dir = std::env::temp_dir().join("virelai_pyo3_test_err");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let script = dir.join("bad.py");
    fs::write(&script, "def broken(:\n  pass").unwrap();

    let mut runtime = PyO3Runtime::new().expect("Failed to init PyO3");
    let result = runtime.load_script(&script);
    assert!(result.is_err());

    let _ = fs::remove_dir_all(&dir);
}
```

- [ ] **Step 3: Verify and commit**

Run: `cargo test -p virelai_script --features pyo3-runtime` (requires Python).

```bash
git add crates/virelai_script/src/pyo3_runtime.rs crates/virelai_script/tests/pyo3_integration_test.rs
git commit -m "feat: PyO3Runtime implementing ScriptRuntime with CPython embedding"
```

---

### Task 11: RustPython Runtime Stub — virelai_script

**Files:**
- Modify: `crates/virelai_script/src/rustpython_runtime.rs`

- [ ] **Step 1: Implement stub**

Replace `crates/virelai_script/src/rustpython_runtime.rs`:

```rust
//! Stub RustPython runtime for WASM targets.
//! Not yet fully implemented — all methods return Ok/empty and log warnings.

use std::path::Path;

use crate::actions::ScriptAction;
use crate::runtime::{EventData, ScriptRuntime};

pub struct RustPythonRuntime;

impl RustPythonRuntime {
    pub fn new() -> Result<Self, String> {
        log::warn!("RustPython runtime is not yet fully implemented");
        Ok(Self)
    }
}

impl ScriptRuntime for RustPythonRuntime {
    fn load_script(&mut self, path: &Path) -> Result<(), String> {
        log::warn!("RustPython load_script not implemented: {}", path.display());
        Ok(())
    }

    fn reload_script(&mut self, path: &Path) -> Result<(), String> {
        log::warn!("RustPython reload_script not implemented: {}", path.display());
        Ok(())
    }

    fn dispatch_event(&mut self, event_name: &str, _event_data: &EventData) -> Vec<ScriptAction> {
        log::warn!("RustPython dispatch_event not implemented: {}", event_name);
        Vec::new()
    }

    fn evaluate(&mut self, code: &str) -> Result<String, String> {
        log::warn!("RustPython evaluate not implemented");
        Err("RustPython runtime not yet implemented".to_string())
    }

    fn registered_handlers(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}
```

- [ ] **Step 2: Verify compiles with rustpython feature**

Run: `cargo check -p virelai_script --no-default-features --features rustpython-runtime`

Note: This requires the `rustpython-vm` crate to be available. If it causes build issues, the implementer may need to adjust the version or skip this check temporarily.

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_script/src/rustpython_runtime.rs
git commit -m "feat: RustPythonRuntime stub for WASM targets"
```

---

### Task 12: Debug Console py Command

**Files:**
- Modify: `crates/virelai_debug/src/commands.rs`

- [ ] **Step 1: Add PyEval variant to ConsoleAction**

In `crates/virelai_debug/src/commands.rs`, add to the `ConsoleAction` enum:

```rust
/// Evaluate Python expression and print result.
PyEval { code: String },
/// Execute Python statement and apply actions.
PyExec { code: String },
```

- [ ] **Step 2: Add "py" to COMMAND_NAMES**

Update the `COMMAND_NAMES` array to include `"py"`:

```rust
pub const COMMAND_NAMES: &[&str] = &[
    "help", "flags", "flag", "inventory", "item", "teleport",
    "room", "hotspots", "stats", "reload", "save", "load", "clear", "overlay", "py",
];
```

- [ ] **Step 3: Add py command handler**

Add a new match arm in `execute_command()` before the `other =>` catch-all:

```rust
"py" => cmd_py(&parts[1..]),
```

Add the handler function:

```rust
fn cmd_py(args: &[&str]) -> (Vec<String>, ConsoleAction) {
    if args.is_empty() {
        return (
            vec!["Usage: py <expression> | py exec <statement>".to_string()],
            ConsoleAction::None,
        );
    }
    if args[0] == "exec" {
        if args.len() < 2 {
            return (
                vec!["Usage: py exec <statement>".to_string()],
                ConsoleAction::None,
            );
        }
        let code = args[1..].join(" ");
        (
            vec![format!("Executing: {}", code)],
            ConsoleAction::PyExec { code },
        )
    } else {
        let code = args.join(" ");
        (
            vec![format!("Evaluating: {}", code)],
            ConsoleAction::PyEval { code },
        )
    }
}
```

- [ ] **Step 4: Add py to help output**

Update the `cmd_help()` function to include:

```rust
"  py <expr>      - Evaluate Python expression".to_string(),
"  py exec <code> - Execute Python statement".to_string(),
```

- [ ] **Step 5: Write tests**

Add tests to the existing test module in `commands.rs` (or create `crates/virelai_debug/tests/commands_test.rs` if tests are external):

```rust
#[test]
fn parse_py_eval() {
    let ctx = make_test_context();
    let (lines, action) = execute_command("py ctx.flags.get(\"has_key\")", &ctx);
    assert!(lines[0].contains("Evaluating"));
    match action {
        ConsoleAction::PyEval { code } => assert_eq!(code, "ctx.flags.get(\"has_key\")"),
        _ => panic!("Expected PyEval"),
    }
}

#[test]
fn parse_py_exec() {
    let ctx = make_test_context();
    let (lines, action) = execute_command("py exec ctx.flags.set(\"test\", True)", &ctx);
    assert!(lines[0].contains("Executing"));
    match action {
        ConsoleAction::PyExec { code } => assert!(code.contains("ctx.flags.set")),
        _ => panic!("Expected PyExec"),
    }
}

#[test]
fn parse_py_no_args() {
    let ctx = make_test_context();
    let (lines, action) = execute_command("py", &ctx);
    assert!(lines[0].contains("Usage"));
    assert!(matches!(action, ConsoleAction::None));
}
```

Note: The tests need a `make_test_context()` helper — check the existing test setup in `commands_test.rs`. If tests are in an external file, import `ConsoleContext` and build one with dummy data.

- [ ] **Step 6: Update main.rs ConsoleAction dispatch**

In `src/main.rs`, find the `match action { ... }` block that handles `ConsoleAction` variants (around line 1280). Add arms for the new variants:

```rust
ConsoleAction::PyEval { code } => {
    // Handled in Task 15 (game loop integration) when runtime is wired
    self.debug_console.push_output("Python scripting not yet wired");
}
ConsoleAction::PyExec { code } => {
    // Handled in Task 15 (game loop integration) when runtime is wired
    self.debug_console.push_output("Python scripting not yet wired");
}
```

These are placeholder arms that will be replaced in Task 15 with actual runtime calls.

- [ ] **Step 7: Verify and commit**

Run: `cargo test -p virelai_debug` and `cargo check --workspace`

```bash
git add crates/virelai_debug/src/commands.rs src/main.rs
git commit -m "feat: add py and py exec commands to debug console"
```

---

### Task 13: Example Scripts & Test Data

**Files:**
- Create: `test_project/scripts/example.py`
- Create: `test_project/scripts/tavern_logic.py`

- [ ] **Step 1: Create test_project/scripts directory**

```bash
mkdir -p test_project/scripts
```

- [ ] **Step 2: Create example.py**

```python
# test_project/scripts/example.py
"""Example script demonstrating the Virelai Python API."""
from virelai import ctx, on_event


@on_event("room.enter")
def on_room_enter(event):
    """Log when entering any room."""
    ctx.log("Entered room: " + str(event.get("room_id", "unknown")))


@on_event("hotspot.interact")
def on_hotspot_interact(event):
    """Log hotspot interactions."""
    ctx.log("Interacted with: " + str(event.get("hotspot_id", "unknown")))
```

- [ ] **Step 3: Create tavern_logic.py**

```python
# test_project/scripts/tavern_logic.py
"""Tavern room logic: innkeeper greeting, locked chest puzzle."""
from virelai import ctx, on_event


@on_event("room.enter")
def on_enter_tavern(event):
    """Play innkeeper greeting on first tavern visit."""
    if event.get("room_id") == "tavern" and not ctx.flags.get("tavern_visited"):
        ctx.dialog.start("innkeeper", "greeting")
        ctx.flags.set("tavern_visited", True)
        ctx.log("Tavern intro triggered")


@on_event("hotspot.interact")
def on_locked_chest(event):
    """Handle the locked chest interaction."""
    if event.get("hotspot_id") == "locked_chest":
        if ctx.inventory.has("rusty_key"):
            ctx.flags.set("chest_opened", True)
            ctx.inventory.remove("rusty_key")
            ctx.draw.text("The chest creaks open!", 400, 300, scale=2.0)
        else:
            ctx.draw.text("It's locked. You need a key.", 400, 300, scale=2.0)


@on_event("item.pickup")
def on_key_pickup(event):
    """Show hint when key is picked up."""
    if event.get("item_id") == "rusty_key":
        ctx.draw.text(
            "This might open something...", 400, 350,
            scale=1.5, color=(200, 200, 100, 255)
        )
```

- [ ] **Step 4: Verify scripts are discovered by asset catalog**

If the test project path can be resolved, run a manual check:
```bash
ls test_project/scripts/*.py
```
Should list `example.py` and `tavern_logic.py`.

- [ ] **Step 5: Commit**

```bash
git add test_project/scripts/
git commit -m "feat: add example Python scripts for testing"
```

---

### Task 14: Editor Scripts Tab

**Files:**
- Create: `crates/virelai_editor/src/panels/scripts_tab.rs`
- Modify: `crates/virelai_editor/src/panels/mod.rs`
- Modify: `crates/virelai_editor/src/panels/inspector.rs`
- Modify: `crates/virelai_editor/src/state.rs`
- Modify: `crates/virelai_editor_bin/src/main.rs`

- [ ] **Step 1: Create scripts_tab.rs**

Create `crates/virelai_editor/src/panels/scripts_tab.rs`:

```rust
use egui::Ui;

/// State for the Scripts tab in the editor.
pub struct ScriptsTabState {
    /// Currently selected script index (if any).
    pub selected_script: Option<usize>,
}

impl ScriptsTabState {
    pub fn new() -> Self {
        Self { selected_script: None }
    }
}

impl Default for ScriptsTabState {
    fn default() -> Self {
        Self::new()
    }
}

/// Data needed to render the scripts tab (passed in from editor state).
pub struct ScriptsTabData {
    /// List of script relative paths from the asset catalog.
    pub script_paths: Vec<String>,
    /// Handler registry entries: (event_name, script_path, handler_name).
    pub handler_entries: Vec<(String, String, String)>,
}

/// Render the Scripts tab panel.
pub fn render_scripts_tab(ui: &mut Ui, state: &mut ScriptsTabState, data: &ScriptsTabData) {
    ui.horizontal(|ui| {
        ui.heading("Scripts");
        ui.label(format!("({} files)", data.script_paths.len()));
    });

    ui.separator();

    // Script list
    egui::ScrollArea::vertical()
        .id_salt("scripts_list")
        .max_height(200.0)
        .show(ui, |ui| {
            for (i, path) in data.script_paths.iter().enumerate() {
                let handler_count = data.handler_entries.iter()
                    .filter(|(_, sp, _)| sp == path)
                    .count();
                let label = format!("{} ({} handlers)", path, handler_count);
                let selected = state.selected_script == Some(i);
                if ui.selectable_label(selected, &label).clicked() {
                    state.selected_script = Some(i);
                }
            }
        });

    ui.separator();

    // Handler details for selected script
    if let Some(idx) = state.selected_script {
        if let Some(script_path) = data.script_paths.get(idx) {
            ui.label(format!("Handlers in: {}", script_path));
            let handlers: Vec<_> = data.handler_entries.iter()
                .filter(|(_, sp, _)| sp == script_path)
                .collect();
            for (event, _, handler_name) in &handlers {
                ui.label(format!("  {} -> {}", event, handler_name));
            }
            if handlers.is_empty() {
                ui.label("  (no handlers registered)");
            }

            ui.separator();

            // "Edit in IDE" button
            if ui.button("Edit in IDE").clicked() {
                open_in_editor(script_path);
            }
        }
    }
}

/// Open a file in the system's default editor.
fn open_in_editor(path: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd").args(["/C", "start", "", path]).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}
```

- [ ] **Step 2: Add scripts_tab to panels/mod.rs**

In `crates/virelai_editor/src/panels/mod.rs`, add:

```rust
pub mod scripts_tab;
```

- [ ] **Step 3: Add ScriptsTabState to editor state**

In `crates/virelai_editor/src/state.rs`, add the scripts tab state field to the editor state struct (the exact struct name depends on the current code — look for the main editor state struct and add):

```rust
pub scripts_tab: crate::panels::scripts_tab::ScriptsTabState,
```

Initialize it in the constructor with `ScriptsTabState::new()`.

- [ ] **Step 4: Add script_hooks dropdown to hotspot inspector**

In `crates/virelai_editor/src/panels/inspector.rs`, find where hotspot fields are rendered. After the existing fields (dialog_ref, pickup_item, visible_when, interactable_when), add:

```rust
// Script hooks dropdown
ui.horizontal(|ui| {
    ui.label("Script:");
    // A simple text input for now — dropdown with script list can be refined later
    let mut hooks = hotspot.script_hooks.clone().unwrap_or_default();
    if ui.text_edit_singleline(&mut hooks).changed() {
        hotspot.script_hooks = if hooks.is_empty() { None } else { Some(hooks) };
    }
});
```

Note: The exact implementation depends on how the inspector currently accesses hotspot data. The implementer should match the existing pattern for other optional fields like `dialog_ref`.

- [ ] **Step 5: Wire Scripts tab into editor_bin**

In `crates/virelai_editor_bin/src/main.rs`, find where bottom tabs are rendered (Console, Assets, Animation, Dialog Graph). Add a "Scripts" tab using the same pattern. When the tab is selected, call `render_scripts_tab()` with data populated from the asset catalog and handler registry.

The editor needs access to script data. Since the editor doesn't own the `ScriptRuntime`, the handler list should come from the runtime's `registered_handlers()` method. For the initial implementation, pass an empty handler list — the full wiring happens when the game loop initializes the runtime (Task 15).

- [ ] **Step 6: Verify and commit**

Run: `cargo check --workspace`

```bash
git add crates/virelai_editor/src/panels/scripts_tab.rs crates/virelai_editor/src/panels/mod.rs \
    crates/virelai_editor/src/panels/inspector.rs crates/virelai_editor/src/state.rs \
    crates/virelai_editor_bin/src/main.rs
git commit -m "feat: editor Scripts tab with handler list, Edit in IDE, hotspot script_hooks"
```

---

### Task 15: Game Loop Integration

**Files:**
- Modify: `src/main.rs` (targeted changes — NOT a full rewrite)

This task wires the ScriptRuntime into the game loop. All changes are targeted additions/modifications to specific sections of `main.rs`.

- [ ] **Step 1: Add imports**

Near the top of `src/main.rs` (around line 42, with the other use statements), add:

```rust
use virelai_script::actions::{ScriptAction, ScriptDrawCommand};
use virelai_script::runtime::{ScriptRuntime, event_to_data};
#[cfg(feature = "pyo3-runtime")]
use virelai_script::pyo3_runtime::PyO3Runtime;
use virelai_script::loader::discover_scripts;
```

- [ ] **Step 2: Add script state fields to the game state struct**

Find the main game state struct (it holds `event_bus`, `scene_manager`, etc.). Add:

```rust
/// Python script runtime (None if initialization failed).
script_runtime: Option<Box<dyn ScriptRuntime>>,
/// Persistent draw commands from scripts (rendered at depth 890).
script_draw_commands: Vec<ScriptDrawCommand>,
```

- [ ] **Step 3: Initialize ScriptRuntime in run_game()**

In the setup section of `run_game()` (after project context is loaded, around line 3130), add:

```rust
// Initialize Python scripting
let mut script_runtime: Option<Box<dyn ScriptRuntime>> = None;
if let Some(ref ctx) = project_ctx {
    match PyO3Runtime::new() {
        Ok(mut runtime) => {
            let scripts = discover_scripts(&ctx.scripts_dir());
            for script_path in &scripts {
                if let Err(e) = runtime.load_script(script_path) {
                    log::error!("Failed to load script {}: {}", script_path.display(), e);
                }
            }
            let handler_count: usize = runtime.registered_handlers().len();
            log::info!("Script runtime: {} scripts loaded, {} handlers", scripts.len(), handler_count);
            script_runtime = Some(Box::new(runtime));
        }
        Err(e) => {
            log::error!("Failed to initialize Python runtime: {}", e);
        }
    }
}
```

Pass `script_runtime` and an empty `Vec::<ScriptDrawCommand>::new()` into the game state struct.

- [ ] **Step 4: Implement build_engine_snapshot()**

Add a method to the game state struct that captures the current engine state into an `EngineContextSnapshot`. This is called before dispatching events so Python handlers have access to up-to-date state:

```rust
fn build_engine_snapshot(&self) -> EngineContextSnapshot {
    EngineContextSnapshot {
        flags: self.flags.all_flags().clone(),
        inventory_items: self.inventory.items().to_vec(),
        current_room_id: self.scene_manager.current_room_id()
            .unwrap_or("").to_string(),
        hotspot_names: self.hotspot_map.keys().cloned().collect(),
        player_position: (self.player_pos.x, self.player_pos.y),
        camera_position: (self.camera.position().x, self.camera.position().y),
        animation_state: self.anim_state_machine.current_state().to_string(),
        dialog_active: self.dialog_state.is_some(),
    }
}
```

**NOTE:** The exact field names and accessor methods must match the actual game state struct. The implementer should check existing field names (e.g., `self.flags` vs `self.flag_store`) and adjust accordingly.

- [ ] **Step 5: Refactor event dispatch to interleave Python handlers**

Find the `self.event_bus.dispatch()` call (around line 2732). Replace it with:

```rust
// -- Dispatch events with Python interleaving --
// Build snapshot BEFORE dispatching so Python handlers see current state
if let Some(ref mut runtime) = self.script_runtime {
    runtime.set_snapshot(self.build_engine_snapshot());
}

let events = self.event_bus.dispatch_iter();
for event in &events {
    // Run engine handlers (System, Plugin priority)
    self.event_bus.dispatch_to_handlers(event);

    // Run Python handlers (Script priority)
    if let Some(ref mut runtime) = self.script_runtime {
        if let Some((event_name, event_data)) = event_to_data(event) {
            let actions = runtime.dispatch_event(&event_name, &event_data);
            for action in actions {
                self.apply_script_action(action);
            }
        }
    }
}
```

**NOTE:** The `set_snapshot()` call stores the snapshot in the runtime's `current_snapshot` field. The `dispatch_event()` implementation (see Task 10) copies it into the thread-local `SNAPSHOT` before calling Python handlers. This keeps the snapshot consistent for the entire dispatch cycle.

- [ ] **Step 6: Implement apply_script_action method**

Add a method to the game state struct:

```rust
fn apply_script_action(&mut self, action: ScriptAction) {
    match action {
        ScriptAction::SetFlag { key, value } => {
            self.flag_store.set(&key, value);
        }
        ScriptAction::AddItem { item_id } => {
            self.inventory.add_item(&item_id);
        }
        ScriptAction::RemoveItem { item_id } => {
            self.inventory.remove_item(&item_id);
        }
        ScriptAction::StartDialog { character_id, start_node } => {
            // Use existing dialog start logic
            // self.start_dialog(&character_id, &start_node);
            log::info!("Script: start dialog {} at {}", character_id, start_node);
        }
        ScriptAction::GoToRoom { room_id } => {
            if self.scene_manager.has_room(&room_id) {
                self.transition_to_room(&room_id, "script");
            } else {
                log::warn!("Script: room '{}' not found", room_id);
            }
        }
        ScriptAction::SetPlayerPosition { x, y } => {
            self.player_pos = virelai_core::Vector2 { x, y };
        }
        ScriptAction::WalkPlayerTo { x, y } => {
            // Queue a walk path to target
            log::info!("Script: walk player to ({}, {})", x, y);
        }
        ScriptAction::SetCameraPosition { x, y } => {
            self.camera.set_position(x, y);
        }
        ScriptAction::SetCameraFollowSpeed { speed } => {
            self.camera.set_follow_speed(speed);
        }
        ScriptAction::PlayMusic { path } => {
            if let Some(ref mut audio) = self.audio_engine {
                let _ = audio.play_music(&path);
            }
        }
        ScriptAction::StopMusic => {
            if let Some(ref mut audio) = self.audio_engine {
                audio.stop_music();
            }
        }
        ScriptAction::SetAnimationState { state_name } => {
            self.anim_state_machine.set_state(&state_name);
        }
        ScriptAction::DrawText { text, x, y, scale, color } => {
            self.script_draw_commands.push(ScriptDrawCommand::Text { text, x, y, scale, color });
        }
        ScriptAction::DrawRect { x, y, w, h, color } => {
            self.script_draw_commands.push(ScriptDrawCommand::Rect { x, y, w, h, color });
        }
        ScriptAction::ClearDrawing => {
            self.script_draw_commands.clear();
        }
        ScriptAction::Log { message } => {
            log::info!("[Script] {}", message);
            self.debug_console.push_output(&format!("[py] {}", message));
        }
    }
}
```

**Important:** The exact field names (`self.flag_store`, `self.inventory`, etc.) must match the actual game state struct. The implementer should check the existing field names and adjust. The `StartDialog` and `WalkPlayerTo` actions need to hook into existing methods — use `log::info!` as placeholder if the exact method isn't clear.

- [ ] **Step 7: Render script draw commands**

In the render section of the game loop (where draw commands are submitted to the renderer), add after game object rendering but before UI rendering:

```rust
// Render script draw commands at depth 890
for cmd in &self.script_draw_commands {
    match cmd {
        ScriptDrawCommand::Text { text, x, y, scale, color } => {
            let c = virelai_core::Color {
                r: color.0 as f32 / 255.0,
                g: color.1 as f32 / 255.0,
                b: color.2 as f32 / 255.0,
                a: color.3 as f32 / 255.0,
            };
            self.font.draw_text(&mut self.renderer, text, virelai_core::Vector2 { x: *x, y: *y }, c, *scale, 890.0, 0.0);
        }
        ScriptDrawCommand::Rect { x, y, w, h, color } => {
            let c = virelai_core::Color {
                r: color.0 as f32 / 255.0,
                g: color.1 as f32 / 255.0,
                b: color.2 as f32 / 255.0,
                a: color.3 as f32 / 255.0,
            };
            self.renderer.draw_rect(virelai_core::Rect { x: *x, y: *y, w: *w, h: *h }, c, 890.0, 0.0);
        }
    }
}
```

- [ ] **Step 8: Wire hot reload for .py files**

Find where the `FileWatcher` processes changed files (there should be an existing block that handles `.ron`, `.toml`, etc. changes). Add handling for `.py` files:

```rust
// In the file watcher change handling section:
if path_str.ends_with(".py") {
    if let Some(ref mut runtime) = self.script_runtime {
        match runtime.reload_script(&changed_path) {
            Ok(()) => {
                let count = runtime.registered_handlers().iter()
                    .filter(|(_, sp)| sp == &path_str)
                    .count();
                log::info!("Hot reloaded: {} ({} handlers)", path_str, count);
                self.debug_console.push_output(&format!("Reloaded: {} ({} handlers)", path_str, count));
            }
            Err(e) => {
                log::error!("Failed to reload {}: {}", path_str, e);
                self.debug_console.push_output(&format!("Reload failed: {}: {}", path_str, e));
            }
        }
        self.event_bus.emit(EngineEvent::AssetReloaded {
            path: path_str.clone(),
            asset_type: virelai_core::events::ReloadedAssetType::Script,
        });
    }
}
```

- [ ] **Step 9: Emit RoomEntered/RoomExited during transitions**

Find the room transition method (likely `transition_to_room()` or similar). Add event emissions:

```rust
// Before starting the transition (current room still active):
self.event_bus.emit(EngineEvent::RoomExited { room_id: current_room_id.clone() });

// After the new room is set up:
self.event_bus.emit(EngineEvent::RoomEntered { room_id: new_room_id.clone() });
```

- [ ] **Step 10: Wire py console command to runtime**

Replace the placeholder `ConsoleAction::PyEval` and `ConsoleAction::PyExec` handlers from Task 12 with actual runtime calls:

```rust
ConsoleAction::PyEval { code } => {
    if let Some(ref mut runtime) = self.script_runtime {
        match runtime.evaluate(&code) {
            Ok(result) => self.debug_console.push_output(&result),
            Err(e) => self.debug_console.push_output(&format!("Error: {}", e)),
        }
    } else {
        self.debug_console.push_output("Python runtime not available");
    }
}
ConsoleAction::PyExec { code } => {
    if let Some(ref mut runtime) = self.script_runtime {
        match runtime.execute(&code) {
            Ok(actions) => {
                let count = actions.len();
                for action in actions {
                    self.apply_script_action(action);
                }
                self.debug_console.push_output(&format!("OK ({} actions applied)", count));
            }
            Err(e) => self.debug_console.push_output(&format!("Error: {}", e)),
        }
    } else {
        self.debug_console.push_output("Python runtime not available");
    }
}
```

- [ ] **Step 11: Verify and commit**

Run: `cargo check --workspace`

```bash
git add src/main.rs
git commit -m "feat: integrate ScriptRuntime into game loop with event dispatch, hot reload, console"
```

---

### Task 16: Final Verification + README Update

**Files:**
- Modify: `README.md`

- [ ] **Step 1: Run full test suite**

```bash
cargo test --workspace
```

Fix any failures. Note that PyO3 integration tests require Python — if CI does not have Python, those tests should be gated behind `#[cfg(feature = "pyo3-runtime")]` and not run in default `cargo test`.

- [ ] **Step 2: Run clippy**

```bash
cargo clippy --workspace -- -D warnings
```

Fix any warnings.

- [ ] **Step 3: Update README.md**

Add a "Python Scripting" section to `README.md` after the existing features:

```markdown
### Python Scripting

Scripts in `scripts/` subscribe to engine events via `@on_event` decorators and interact with game systems through a `ctx` object:

- **Event subscriptions:** hotspot.interact, room.enter, room.exit, dialog.start/end, item.pickup/remove/use, flag.changed
- **API access:** flags, inventory, dialog, scene, camera, audio, animation, player, drawing overlay
- **Hot reload:** Edit scripts while running — changes picked up automatically
- **Debug console:** `py <expr>` to evaluate, `py exec <code>` to execute
- **Editor integration:** Scripts tab, handler registry, hotspot script attachment
```

- [ ] **Step 4: Manual testing checklist**

Run through these scenarios with the test project:

1. Start the game with `test_project/scripts/` containing `tavern_logic.py`
2. Enter the tavern room — verify the innkeeper dialog starts (if room/dialog data exists)
3. Open the debug console (backtick key) and run `py ctx.flags.get("tavern_visited")` — should return `True`
4. Run `py exec ctx.flags.set("test_flag", True)` — verify with `flag get test_flag`
5. Edit `tavern_logic.py` while the game is running — verify hot reload message in console
6. Open the editor — verify Scripts tab shows loaded scripts and handler counts
7. Select a hotspot in the inspector — verify script_hooks field appears

- [ ] **Step 5: Commit**

```bash
git add README.md
git commit -m "docs: add Python scripting section to README, final verification"
```
