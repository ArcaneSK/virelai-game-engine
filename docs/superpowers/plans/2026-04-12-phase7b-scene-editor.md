# Phase 7b: Scene Editor -- Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a standalone scene editor with egui UI panels, wgpu-rendered viewport, visual room editing (hotspots, walk areas, exits, layers, walkbehinds), undo/redo, asset browser, animation preview, and dialog graph visualization.

**Architecture:** New virelai_editor crate + editor binary target. egui owns the window, wgpu Renderer renders room scene to offscreen texture displayed in egui viewport. Editor overlays via egui Painter. Room data loaded/saved as RON. Undo/redo via command pattern with typed EditCommand variants.

**Tech Stack:** Rust 2021, `egui` + `egui-wgpu` + `egui-winit` (UI), existing wgpu renderer, `ron` + `serde` (I/O).

---

## File Structure

```
crates/
  virelai_editor/
    Cargo.toml
    src/
      lib.rs                 # Re-exports
      state.rs               # EditorState, SelectedEntity, EditMode, BottomTab
      undo.rs                # EditCommand, DuplicatedEntity, UndoHistory
      viewport.rs            # Offscreen rendering, coordinate conversion, overlays
      io.rs                  # Room load/save, new room creation
      interaction.rs         # Viewport mouse/keyboard handling, entity hit testing
      panels/
        mod.rs               # Panel module re-exports
        scene_tree.rs        # Left panel tree view
        inspector.rs         # Right panel property editor
        toolbar.rs           # Viewport toolbar (mode buttons, grid, zoom)
        console_tab.rs       # Bottom console tab
        asset_browser.rs     # Bottom asset browser tab
        anim_preview.rs      # Bottom animation preview tab
        dialog_graph.rs      # Bottom dialog graph tab
    tests/
      undo_test.rs           # Undo/redo command tests
      io_test.rs             # Room serialization round-trip tests
      state_test.rs          # EditorState defaults and mode switching
      interaction_test.rs    # Coordinate conversion and hit testing
  virelai_editor_bin/
    Cargo.toml               # Separate package with egui-wgpu, egui-winit, wgpu, winit deps
    src/
      main.rs                # Editor binary entry point
  virelai_scene/src/
    room.rs                  # Add Serialize derive to all room types
  virelai_render/src/
    renderer.rs              # Add device() and queue() pub accessors
src/
  main.rs                    # Add "editor" CLI subcommand (prints instructions)
```

---

### Task 1: Dependencies & Crate Setup

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Create: `crates/virelai_editor/Cargo.toml`
- Create: `crates/virelai_editor/src/lib.rs`
- Create: stub modules for `state.rs`, `undo.rs`, `viewport.rs`, `io.rs`, `interaction.rs`, `panels/mod.rs` and sub-panels
- Create: `crates/virelai_editor_bin/Cargo.toml` + `src/main.rs` (editor binary package)

- [ ] **Step 1: Add egui ecosystem to workspace dependencies**

In root `Cargo.toml`, add to `[workspace.dependencies]`:
```toml
virelai_editor = { path = "crates/virelai_editor" }
egui = "0.31"
egui-wgpu = "0.31"
egui-winit = "0.31"
```

**IMPORTANT:** Check `cargo search egui` at implementation time and use the latest stable version. The egui-wgpu and egui-winit versions MUST match the egui version exactly. The spec says 0.31 but this may have changed.

Do **NOT** add `wgpu` and `winit` to `[workspace.dependencies]`. They are already used by `virelai_render` and the root binary respectively, but as per-crate dependencies, not workspace-wide. The editor binary package will add them directly to its own `Cargo.toml` to avoid polluting the main game binary.

- [ ] **Step 2: Add virelai_editor and virelai_editor_bin to workspace members**

In root `Cargo.toml`, add to `[workspace]` members array:
```toml
"crates/virelai_editor",
"crates/virelai_editor_bin",
```

- [ ] **Step 3: Create virelai_editor crate**

Create `crates/virelai_editor/Cargo.toml`:
```toml
[package]
name = "virelai_editor"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core = { workspace = true }
virelai_scene = { workspace = true }
virelai_render = { workspace = true }
virelai_project = { workspace = true }
virelai_asset = { workspace = true }
virelai_debug = { workspace = true }
virelai_dialog = { workspace = true }
virelai_anim = { workspace = true }
egui = { workspace = true }
ron = { workspace = true }
serde = { workspace = true }
log = { workspace = true }

[dev-dependencies]
pretty_assertions = { workspace = true }
```

- [ ] **Step 4: Create stub modules**

Create `crates/virelai_editor/src/lib.rs`:
```rust
pub mod state;
pub mod undo;
pub mod viewport;
pub mod io;
pub mod interaction;
pub mod panels;
```

Create stub files for each module (`state.rs`, `undo.rs`, `viewport.rs`, `io.rs`, `interaction.rs`) with empty or minimal content:
```rust
// placeholder
```

Create `crates/virelai_editor/src/panels/mod.rs`:
```rust
pub mod scene_tree;
pub mod inspector;
pub mod toolbar;
pub mod console_tab;
pub mod asset_browser;
pub mod anim_preview;
pub mod dialog_graph;
```

Create empty stubs for each panel sub-module.

- [ ] **Step 5: Create editor binary package**

The editor is a **separate workspace package** (`crates/virelai_editor_bin/`) rather than a `src/bin/editor.rs` target. This avoids polluting the main game binary's dependency tree with egui, egui-wgpu, and egui-winit. The root `[dependencies]` are shared by all `[[bin]]` targets in the root package, so a separate package is necessary.

Create `crates/virelai_editor_bin/Cargo.toml`:
```toml
[package]
name = "virelai_editor_bin"
version.workspace = true
edition.workspace = true

[[bin]]
name = "virelai-editor"
path = "src/main.rs"

[dependencies]
virelai_editor = { workspace = true }
virelai_core = { workspace = true }
virelai_scene = { workspace = true }
virelai_render = { workspace = true }
virelai_project = { workspace = true }
virelai_asset = { workspace = true }
egui = { workspace = true }
egui-wgpu = { workspace = true }
egui-winit = { workspace = true }
wgpu = "23"
winit = "0.30"
clap = { workspace = true }
log = { workspace = true }
env_logger = { workspace = true }
```

Create `crates/virelai_editor_bin/src/main.rs`:
```rust
fn main() {
    println!("Virelai Scene Editor -- not yet implemented");
}
```

Run with: `cargo run -p virelai_editor_bin` (or `cargo run --bin virelai-editor`).

- [ ] **Step 6: Verify `cargo check --workspace` passes**

Run `cargo check --workspace` and fix any dependency resolution issues.

---

### Task 2: Add Serialize to Room Types

**Files:**
- Modify: `crates/virelai_scene/src/room.rs`

- [ ] **Step 1: Add Serialize derive to all room types**

In `crates/virelai_scene/src/room.rs`, change the import and derives:

```rust
use serde::{Deserialize, Serialize};
```

Add `Serialize` to every struct derive:
- `RoomDef` -- `#[derive(Debug, Clone, Serialize, Deserialize)]`
- `LayerDef` -- `#[derive(Debug, Clone, Serialize, Deserialize)]`
- `WalkAreaDef` -- `#[derive(Debug, Clone, Serialize, Deserialize)]`
- `WalkbehindDef` -- `#[derive(Debug, Clone, Serialize, Deserialize)]`
- `HotspotDef` -- `#[derive(Debug, Clone, Serialize, Deserialize)]`
- `ExitDef` -- `#[derive(Debug, Clone, Serialize, Deserialize)]`

Verify `virelai_scene/Cargo.toml` already has `serde = { workspace = true }` with the `derive` feature. The workspace dependency already specifies `features = ["derive"]`, so this should work. If not, add it.

- [ ] **Step 2: Add `to_ron_pretty()` helper to RoomDef**

Add to the `impl RoomDef` block:
```rust
/// Serialize this room to a pretty-printed RON string.
pub fn to_ron_pretty(&self) -> Result<String, String> {
    let config = ron::ser::PrettyConfig::new()
        .depth_limit(6)
        .struct_names(true);
    ron::ser::to_string_pretty(self, config)
        .map_err(|e| format!("Failed to serialize room to RON: {e}"))
}
```

- [ ] **Step 3: Add round-trip test**

Create a test in `crates/virelai_scene/tests/` or add to existing tests:
```rust
#[test]
fn room_serialize_deserialize_round_trip() {
    let room = RoomDef {
        id: "test_room".into(),
        background_color: (0.1, 0.2, 0.3, 1.0),
        layers: vec![LayerDef { image: "bg.png".into(), scroll_factor: 1.0, depth: 0.0 }],
        walk_areas: vec![WalkAreaDef { id: "main".into(), polygon: vec![(0.0, 0.0), (100.0, 0.0), (100.0, 80.0)] }],
        walkbehinds: vec![],
        hotspots: vec![HotspotDef {
            id: "lamp".into(), name: "Old Lamp".into(),
            region: (10.0, 20.0, 30.0, 40.0), walk_to: Some((25.0, 60.0)),
            actions: [("look".into(), "A dusty lamp.".into())].into(),
            dialog_ref: None, pickup_item: None,
            visible_when: vec![], interactable_when: vec![],
        }],
        exits: vec![ExitDef { id: "door".into(), target_room: "hallway".into(), region: (90.0, 10.0, 10.0, 60.0), transition: "fade".into() }],
        music: None,
    };
    let ron_str = room.to_ron_pretty().unwrap();
    let deserialized = RoomDef::from_ron(&ron_str).unwrap();
    assert_eq!(deserialized.id, room.id);
    assert_eq!(deserialized.hotspots.len(), 1);
    assert_eq!(deserialized.hotspots[0].id, "lamp");
    assert_eq!(deserialized.exits.len(), 1);
    assert_eq!(deserialized.walk_areas[0].polygon.len(), 3);
}
```

- [ ] **Step 4: `cargo test -p virelai_scene`**

---

### Task 3: Renderer Accessors

**Files:**
- Modify: `crates/virelai_render/src/renderer.rs`

- [ ] **Step 1: Add device() and queue() pub accessors**

Add to the `impl Renderer` block in `crates/virelai_render/src/renderer.rs`:
```rust
/// Access the wgpu Device (needed by editor for offscreen texture creation).
pub fn device(&self) -> &wgpu::Device {
    &self.device
}

/// Access the wgpu Queue (needed by editor for offscreen texture submission).
pub fn queue(&self) -> &wgpu::Queue {
    &self.queue
}

/// Access the surface format (needed by editor for compatible texture creation).
pub fn surface_format(&self) -> wgpu::TextureFormat {
    self.surface_config.format
}
```

- [ ] **Step 2: `cargo check -p virelai_render`**

---

### Task 4: Editor CLI Subcommand

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Add Editor variant to Commands enum**

In `src/main.rs`, add to the `Commands` enum:
```rust
/// Open the scene editor
Editor {
    /// Path to project directory or project.toml
    #[arg(long)]
    project: Option<String>,
},
```

- [ ] **Step 2: Route to editor binary in main()**

In the command dispatch section of `main()`, add the handler:
```rust
Some(Commands::Editor { project }) => {
    println!("Scene Editor is a separate binary.");
    println!("Run: cargo run -p virelai_editor_bin -- {}", 
        project.as_deref().map(|p| format!("--project {p}")).unwrap_or_default());
    return;
}
```

Note: The editor is a separate workspace package (`crates/virelai_editor_bin/`) because it has its own winit event loop, wgpu setup, and egui dependencies that should not pollute the game binary. It does NOT use the game's `App` struct.

- [ ] **Step 3: `cargo check`**

---

### Task 5: EditorState & Types (TDD)

**Files:**
- Modify: `crates/virelai_editor/src/state.rs`
- Create: `crates/virelai_editor/tests/state_test.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_editor/tests/state_test.rs`:
```rust
use virelai_editor::state::*;

#[test]
fn default_editor_state() {
    let state = EditorState::default();
    assert!(state.current_room.is_none());
    assert!(!state.dirty);
    assert_eq!(state.mode, EditMode::Select);
    assert_eq!(state.zoom_level, 1.0);
    assert!(state.show_hotspots);
    assert!(state.show_walkareas);
    assert!(state.show_exits);
    assert!(state.show_walkbehinds);
    assert_eq!(state.active_tab, BottomTab::Console);
    assert_eq!(state.grid_size, 8.0);
}

#[test]
fn mode_switching() {
    let mut state = EditorState::default();
    state.mode = EditMode::PlaceHotspot;
    assert_eq!(state.mode, EditMode::PlaceHotspot);
    state.mode = EditMode::EditWalkArea;
    assert!(state.drawing_polygon.is_empty());
}

#[test]
fn selected_entity_equality() {
    let a = SelectedEntity::Hotspot("lamp".into());
    let b = SelectedEntity::Hotspot("lamp".into());
    let c = SelectedEntity::Exit("door".into());
    assert_eq!(a, b);
    assert_ne!(a, c);
}
```

- [ ] **Step 2: Implement types in state.rs**

```rust
use std::path::PathBuf;
use virelai_core::Vector2;
use virelai_scene::room::RoomDef;
use virelai_asset::catalog::AssetType;

use crate::undo::UndoHistory;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectedEntity {
    Layer(usize),       // positional index (layers lack unique IDs; image paths may be shared)
    Hotspot(String),    // hotspot.id
    WalkArea(String),   // walk_area.id
    Exit(String),       // exit.id
    Walkbehind(String), // walkbehind image path (unique within room)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditMode {
    Select,
    PlaceHotspot,
    EditWalkArea,
    PlaceExit,
    PlaceWalkbehind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottomTab {
    Console,
    AssetBrowser,
    AnimationPreview,
    DialogGraph,
}

pub struct EditorState {
    // Room data
    pub current_room: Option<RoomDef>,
    pub current_room_path: Option<PathBuf>,
    pub dirty: bool,

    // Selection
    pub selected_entity: Option<SelectedEntity>,
    pub hover_entity: Option<SelectedEntity>,

    // Edit mode
    pub mode: EditMode,
    pub drawing_rect: Option<(Vector2, Vector2)>,
    pub drawing_polygon: Vec<(f32, f32)>,

    // Viewport
    pub camera_offset: Vector2,
    pub zoom_level: f32,
    pub grid_visible: bool,
    pub snap_to_grid: bool,
    pub grid_size: f32,

    // Overlay visibility
    pub show_hotspots: bool,
    pub show_walkareas: bool,
    pub show_exits: bool,
    pub show_walkbehinds: bool,

    // Undo
    pub undo_history: UndoHistory,

    // Bottom tabs
    pub active_tab: BottomTab,
    pub asset_browser_filter: AssetType,
    pub selected_asset: Option<String>,

    // Animation preview
    pub anim_sheet_path: Option<String>,
    pub anim_cell_width: u32,
    pub anim_cell_height: u32,
    pub anim_frame_rate: f32,
    pub anim_playing: bool,
    pub anim_current_frame: usize,
    pub anim_elapsed: f32,

    // Console
    pub console_input: String,
    pub console_output: Vec<String>,

    // Dialog graph
    pub dialog_graph_path: Option<String>,
    pub dialog_graph_offset: Vector2,
    pub dialog_graph_zoom: f32,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            current_room: None,
            current_room_path: None,
            dirty: false,
            selected_entity: None,
            hover_entity: None,
            mode: EditMode::Select,
            drawing_rect: None,
            drawing_polygon: Vec::new(),
            camera_offset: Vector2::ZERO,
            zoom_level: 1.0,
            grid_visible: false,
            snap_to_grid: false,
            grid_size: 8.0,
            show_hotspots: true,
            show_walkareas: true,
            show_exits: true,
            show_walkbehinds: true,
            undo_history: UndoHistory::new(),
            active_tab: BottomTab::Console,
            asset_browser_filter: AssetType::Texture,
            selected_asset: None,
            anim_sheet_path: None,
            anim_cell_width: 32,
            anim_cell_height: 32,
            anim_frame_rate: 10.0,
            anim_playing: false,
            anim_current_frame: 0,
            anim_elapsed: 0.0,
            console_input: String::new(),
            console_output: Vec::new(),
            dialog_graph_path: None,
            dialog_graph_offset: Vector2::ZERO,
            dialog_graph_zoom: 1.0,
        }
    }
}
```

- [ ] **Step 3: `cargo test -p virelai_editor`**

---

### Task 6: Undo/Redo System (TDD)

**Files:**
- Modify: `crates/virelai_editor/src/undo.rs`
- Create: `crates/virelai_editor/tests/undo_test.rs`

- [ ] **Step 1: Write undo tests first**

Create `crates/virelai_editor/tests/undo_test.rs` with tests for:
- `apply_move_entity` -- apply MoveEntity, verify hotspot position changed
- `undo_move_entity` -- undo, verify position restored
- `redo_after_undo` -- redo, verify position changed again
- `redo_cleared_on_new_edit` -- after undo, apply new edit, redo stack is empty
- `add_delete_hotspot_round_trip` -- add hotspot, undo removes it, redo adds it back
- `modify_string_field` -- change hotspot name, undo restores old name
- `reorder_layer` -- swap layer positions, undo restores original order

Key test structure (apply modifies a RoomDef in place):
```rust
#[test]
fn apply_move_entity() {
    let mut room = test_room();
    let mut history = UndoHistory::new();
    let cmd = EditCommand::MoveEntity {
        entity: SelectedEntity::Hotspot("lamp".into()),
        old_pos: (10.0, 20.0),
        new_pos: (50.0, 60.0),
    };
    UndoHistory::apply(&mut history, cmd, &mut room);
    assert_eq!(room.hotspots[0].region.0, 50.0);
    assert_eq!(room.hotspots[0].region.1, 60.0);
}

#[test]
fn undo_move_entity() {
    let mut room = test_room();
    let mut history = UndoHistory::new();
    let cmd = EditCommand::MoveEntity { /* ... */ };
    UndoHistory::apply(&mut history, cmd, &mut room);
    UndoHistory::undo(&mut history, &mut room);
    assert_eq!(room.hotspots[0].region.0, 10.0); // restored
}
```

- [ ] **Step 2: Implement EditCommand enum**

```rust
use std::collections::HashMap;
use crate::state::SelectedEntity;
use virelai_scene::room::*;

/// All reversible edit operations the editor can perform.
#[derive(Debug, Clone)]
pub enum EditCommand {
    MoveEntity { entity: SelectedEntity, old_pos: (f32, f32), new_pos: (f32, f32) },
    ResizeEntity { entity: SelectedEntity, old_rect: (f32, f32, f32, f32), new_rect: (f32, f32, f32, f32) },
    AddHotspot { index: usize, hotspot: HotspotDef },
    DeleteHotspot { index: usize, hotspot: HotspotDef },
    AddWalkArea { index: usize, walk_area: WalkAreaDef },
    DeleteWalkArea { index: usize, walk_area: WalkAreaDef },
    AddExit { index: usize, exit: ExitDef },
    DeleteExit { index: usize, exit: ExitDef },
    ModifyStringField { entity: SelectedEntity, field: &'static str, old_value: String, new_value: String },
    ModifyFloatField { entity: SelectedEntity, field: &'static str, old_value: f32, new_value: f32 },
    ModifyOptionalStringField { entity: SelectedEntity, field: &'static str, old_value: Option<String>, new_value: Option<String> },
    ModifyRegion { entity: SelectedEntity, old_region: (f32, f32, f32, f32), new_region: (f32, f32, f32, f32) },
    ModifyWalkTo { entity: SelectedEntity, old_value: Option<(f32, f32)>, new_value: Option<(f32, f32)> },
    ModifyStringVec { entity: SelectedEntity, field: &'static str, old_value: Vec<String>, new_value: Vec<String> },
    ModifyActions { entity: SelectedEntity, old_actions: HashMap<String, String>, new_actions: HashMap<String, String> },
    AddWalkAreaVertex { area_index: usize, vertex_index: usize, vertex: (f32, f32) },
    DeleteWalkAreaVertex { area_index: usize, vertex_index: usize, vertex: (f32, f32) },
    AddWalkbehind { id: String, walkbehind: WalkbehindDef },
    DeleteWalkbehind { id: String, walkbehind: WalkbehindDef },
    AddLayer { index: usize, layer: LayerDef },
    DeleteLayer { index: usize, layer: LayerDef },
    ReorderLayer { old_index: usize, new_index: usize },
    RenameEntity { entity: SelectedEntity, old_id: String, new_id: String },
    DuplicateEntity { entity: SelectedEntity, new_id: String, duplicated_data: DuplicatedEntity },
}
```

- [ ] **Step 3: Implement DuplicatedEntity enum**

```rust
#[derive(Debug, Clone)]
pub enum DuplicatedEntity {
    Hotspot(HotspotDef),
    WalkArea(WalkAreaDef),
    Exit(ExitDef),
    Walkbehind(WalkbehindDef),
}
```

- [ ] **Step 4: Implement UndoHistory**

```rust
pub struct UndoHistory {
    undo_stack: Vec<EditCommand>,
    redo_stack: Vec<EditCommand>,
}

impl UndoHistory {
    pub fn new() -> Self {
        Self { undo_stack: Vec::new(), redo_stack: Vec::new() }
    }

    pub fn can_undo(&self) -> bool { !self.undo_stack.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo_stack.is_empty() }

    /// Apply a command: execute forward on room, push to undo stack, clear redo stack.
    /// NOTE: This is an associated function (not `&mut self`) to avoid conflicting borrows
    /// when `UndoHistory` and `RoomDef` are both fields of `EditorState`. The caller
    /// destructures the state into separate field borrows:
    ///   `if let Some(room) = &mut state.current_room { UndoHistory::apply(&mut state.undo_history, cmd, room); }`
    pub fn apply(history: &mut UndoHistory, cmd: EditCommand, room: &mut RoomDef) {
        apply_command(&cmd, room);
        history.undo_stack.push(cmd);
        history.redo_stack.clear();
    }

    /// Undo last command: pop from undo, reverse on room, push to redo.
    /// Associated function -- see `apply()` note on borrow splitting.
    pub fn undo(history: &mut UndoHistory, room: &mut RoomDef) -> bool {
        if let Some(cmd) = history.undo_stack.pop() {
            reverse_command(&cmd, room);
            history.redo_stack.push(cmd);
            true
        } else {
            false
        }
    }

    /// Redo last undone command: pop from redo, apply forward, push to undo.
    /// Associated function -- see `apply()` note on borrow splitting.
    pub fn redo(history: &mut UndoHistory, room: &mut RoomDef) -> bool {
        if let Some(cmd) = history.redo_stack.pop() {
            apply_command(&cmd, room);
            history.undo_stack.push(cmd);
            true
        } else {
            false
        }
    }
}
```

- [ ] **Step 5: Implement `apply_command()` and `reverse_command()`**

These are the core functions that mutate `RoomDef` in place. Each EditCommand variant has a forward (apply) and reverse operation. Implementation pattern:

```rust
fn apply_command(cmd: &EditCommand, room: &mut RoomDef) {
    match cmd {
        EditCommand::MoveEntity { entity, new_pos, .. } => {
            match entity {
                SelectedEntity::Hotspot(id) => {
                    if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                        h.region.0 = new_pos.0;
                        h.region.1 = new_pos.1;
                    }
                }
                SelectedEntity::Exit(id) => {
                    if let Some(e) = room.exits.iter_mut().find(|e| e.id == *id) {
                        e.region.0 = new_pos.0;
                        e.region.1 = new_pos.1;
                    }
                }
                // Walkbehind: update position tuple
                _ => {}
            }
        }
        EditCommand::AddHotspot { index, hotspot } => {
            room.hotspots.insert(*index, hotspot.clone());
        }
        EditCommand::DeleteHotspot { index, .. } => {
            room.hotspots.remove(*index);
        }
        // ... all other variants follow the same pattern
        _ => { /* implement all remaining variants */ }
    }
}

fn reverse_command(cmd: &EditCommand, room: &mut RoomDef) {
    // Each variant does the opposite of apply_command:
    // MoveEntity -> swap old_pos/new_pos
    // AddHotspot -> remove at index
    // DeleteHotspot -> insert at index
    // ModifyStringField -> set old_value
    // ReorderLayer -> swap old_index/new_index (reverse direction)
    // etc.
}
```

Entity lookups use `room.hotspots.iter().find(|h| h.id == id)` (by String ID, not index) to avoid index invalidation when entities are added/deleted.

Layers don't have IDs so layer commands (AddLayer, DeleteLayer, ReorderLayer) use positional index.

- [ ] **Step 6: `cargo test -p virelai_editor` -- all undo tests pass**

---

### Task 7: Editor IO -- Room Load/Save (TDD)

**Files:**
- Modify: `crates/virelai_editor/src/io.rs`
- Create: `crates/virelai_editor/tests/io_test.rs`

- [ ] **Step 1: Write IO tests first**

```rust
use virelai_editor::io::*;
use virelai_scene::room::RoomDef;
use std::path::PathBuf;

#[test]
fn new_room_has_defaults() {
    let room = new_room("my_room");
    assert_eq!(room.id, "my_room");
    assert!(room.layers.is_empty());
    assert!(room.hotspots.is_empty());
    assert!(room.exits.is_empty());
    assert!(room.walk_areas.is_empty());
    assert_eq!(room.background_color, (0.2, 0.2, 0.3, 1.0));
}

#[test]
fn save_and_load_round_trip() {
    let room = new_room("test");
    let dir = std::env::temp_dir().join("virelai_editor_io_test");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("test.ron");
    save_room(&room, &path).unwrap();
    let loaded = load_room(&path).unwrap();
    assert_eq!(loaded.id, "test");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn load_nonexistent_file_returns_error() {
    let result = load_room(&PathBuf::from("/nonexistent/room.ron"));
    assert!(result.is_err());
}
```

- [ ] **Step 2: Implement IO functions**

```rust
use std::path::Path;
use virelai_scene::room::RoomDef;

/// Load a room from a RON file.
pub fn load_room(path: &Path) -> Result<RoomDef, String> {
    RoomDef::from_file(path)
}

/// Save a room to a RON file with pretty formatting.
pub fn save_room(room: &RoomDef, path: &Path) -> Result<(), String> {
    let ron_str = room.to_ron_pretty()?;
    std::fs::write(path, &ron_str)
        .map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

/// Create a blank room with sensible defaults.
pub fn new_room(id: &str) -> RoomDef {
    RoomDef {
        id: id.to_string(),
        background_color: (0.2, 0.2, 0.3, 1.0),
        layers: Vec::new(),
        walk_areas: Vec::new(),
        walkbehinds: Vec::new(),
        hotspots: Vec::new(),
        exits: Vec::new(),
        music: None,
    }
}
```

- [ ] **Step 3: `cargo test -p virelai_editor` -- IO tests pass**

---

### Task 8: Coordinate Conversion (TDD)

**Files:**
- Modify: `crates/virelai_editor/src/viewport.rs`
- Add tests to: `crates/virelai_editor/tests/interaction_test.rs`

- [ ] **Step 1: Write coordinate conversion tests**

```rust
#[test]
fn screen_to_world_identity() {
    // At zoom 1.0, no offset, viewport at origin
    let world = screen_to_world((100.0, 50.0), (0.0, 0.0), 1.0, (0.0, 0.0));
    assert!((world.0 - 100.0).abs() < 0.01);
    assert!((world.1 - 50.0).abs() < 0.01);
}

#[test]
fn screen_to_world_with_zoom() {
    // At zoom 2.0, screen (200, 100) -> world (100, 50)
    let world = screen_to_world((200.0, 100.0), (0.0, 0.0), 2.0, (0.0, 0.0));
    assert!((world.0 - 100.0).abs() < 0.01);
    assert!((world.1 - 50.0).abs() < 0.01);
}

#[test]
fn screen_to_world_with_camera_offset() {
    // Camera at (50, 30), zoom 1.0, screen (100, 70) -> world (150, 100)
    let world = screen_to_world((100.0, 70.0), (0.0, 0.0), 1.0, (50.0, 30.0));
    assert!((world.0 - 150.0).abs() < 0.01);
    assert!((world.1 - 100.0).abs() < 0.01);
}

#[test]
fn round_trip_conversion() {
    let original = (123.4, 567.8);
    let viewport_offset = (20.0, 40.0);
    let zoom = 1.5;
    let camera = (100.0, 200.0);
    let screen = world_to_screen(original, viewport_offset, zoom, camera);
    let back = screen_to_world(screen, viewport_offset, zoom, camera);
    assert!((back.0 - original.0).abs() < 0.01);
    assert!((back.1 - original.1).abs() < 0.01);
}
```

- [ ] **Step 2: Implement conversion functions in viewport.rs**

```rust
/// Convert screen position to world coordinates.
/// viewport_offset: position of the viewport image widget in screen space.
/// zoom: current zoom level.
/// camera_offset: camera position in world space.
pub fn screen_to_world(
    screen_pos: (f32, f32),
    viewport_offset: (f32, f32),
    zoom: f32,
    camera_offset: (f32, f32),
) -> (f32, f32) {
    let vx = screen_pos.0 - viewport_offset.0;
    let vy = screen_pos.1 - viewport_offset.1;
    (vx / zoom + camera_offset.0, vy / zoom + camera_offset.1)
}

/// Convert world coordinates to screen position.
pub fn world_to_screen(
    world_pos: (f32, f32),
    viewport_offset: (f32, f32),
    zoom: f32,
    camera_offset: (f32, f32),
) -> (f32, f32) {
    let vx = (world_pos.0 - camera_offset.0) * zoom;
    let vy = (world_pos.1 - camera_offset.1) * zoom;
    (vx + viewport_offset.0, vy + viewport_offset.1)
}
```

- [ ] **Step 3: `cargo test -p virelai_editor` -- conversion tests pass**

---

### Task 9: Entity Hit Testing (TDD)

**Files:**
- Modify: `crates/virelai_editor/src/interaction.rs`
- Add tests to: `crates/virelai_editor/tests/interaction_test.rs`

- [ ] **Step 1: Write hit testing tests**

```rust
use virelai_editor::interaction::*;
use virelai_scene::room::*;

fn test_room() -> RoomDef {
    RoomDef {
        id: "test".into(),
        background_color: (0.0, 0.0, 0.0, 1.0),
        layers: vec![],
        walk_areas: vec![WalkAreaDef {
            id: "floor".into(),
            polygon: vec![(0.0, 0.0), (100.0, 0.0), (100.0, 80.0), (0.0, 80.0)],
        }],
        walkbehinds: vec![],
        hotspots: vec![HotspotDef {
            id: "lamp".into(), name: "Lamp".into(),
            region: (10.0, 20.0, 30.0, 40.0), walk_to: None,
            actions: Default::default(), dialog_ref: None,
            pickup_item: None, visible_when: vec![], interactable_when: vec![],
        }],
        exits: vec![ExitDef {
            id: "door".into(), target_room: "hall".into(),
            region: (80.0, 10.0, 20.0, 60.0), transition: "fade".into(),
        }],
        music: None,
    }
}

#[test]
fn hotspot_hit_inside() {
    let room = test_room();
    assert_eq!(hotspot_at_point(&room, (25.0, 40.0)), Some("lamp".into()));
}

#[test]
fn hotspot_hit_outside() {
    let room = test_room();
    assert_eq!(hotspot_at_point(&room, (0.0, 0.0)), None);
}

#[test]
fn exit_hit_inside() {
    let room = test_room();
    assert_eq!(exit_at_point(&room, (90.0, 30.0)), Some("door".into()));
}

#[test]
fn exit_hit_outside() {
    let room = test_room();
    assert_eq!(exit_at_point(&room, (50.0, 50.0)), None);
}
```

- [ ] **Step 2: Implement hit testing functions**

```rust
use virelai_scene::room::RoomDef;

/// Test if a point is inside a rect defined as (x, y, w, h).
fn point_in_rect(px: f32, py: f32, rect: (f32, f32, f32, f32)) -> bool {
    px >= rect.0 && px <= rect.0 + rect.2 && py >= rect.1 && py <= rect.1 + rect.3
}

/// Find hotspot under world-space point. Returns hotspot ID if hit.
pub fn hotspot_at_point(room: &RoomDef, world_pos: (f32, f32)) -> Option<String> {
    room.hotspots.iter()
        .find(|h| point_in_rect(world_pos.0, world_pos.1, h.region))
        .map(|h| h.id.clone())
}

/// Find exit under world-space point. Returns exit ID if hit.
pub fn exit_at_point(room: &RoomDef, world_pos: (f32, f32)) -> Option<String> {
    room.exits.iter()
        .find(|e| point_in_rect(world_pos.0, world_pos.1, e.region))
        .map(|e| e.id.clone())
}

/// Find walk area containing world-space point (point-in-polygon test).
/// Returns walk area ID if found.
pub fn walkarea_at_point(room: &RoomDef, world_pos: (f32, f32)) -> Option<String> {
    room.walk_areas.iter()
        .find(|wa| point_in_polygon(world_pos.0, world_pos.1, &wa.polygon))
        .map(|wa| wa.id.clone())
}

/// Ray-casting point-in-polygon test.
fn point_in_polygon(px: f32, py: f32, polygon: &[(f32, f32)]) -> bool {
    let n = polygon.len();
    if n < 3 { return false; }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = polygon[i];
        let (xj, yj) = polygon[j];
        if ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Find any entity at point. Priority: hotspot > exit > walk area.
/// Returns SelectedEntity if found.
pub fn entity_at_point(room: &RoomDef, world_pos: (f32, f32)) -> Option<crate::state::SelectedEntity> {
    use crate::state::SelectedEntity;
    if let Some(id) = hotspot_at_point(room, world_pos) {
        return Some(SelectedEntity::Hotspot(id));
    }
    if let Some(id) = exit_at_point(room, world_pos) {
        return Some(SelectedEntity::Exit(id));
    }
    if let Some(id) = walkarea_at_point(room, world_pos) {
        return Some(SelectedEntity::WalkArea(id));
    }
    None
}
```

- [ ] **Step 3: `cargo test -p virelai_editor` -- hit testing tests pass**

---

### Task 10: Editor Application Shell

**Files:**
- Modify: `crates/virelai_editor_bin/src/main.rs`

This is a larger task. The editor binary sets up its own winit window, wgpu instance, and egui context. It does NOT use the game's `App` struct.

- [ ] **Step 1: Implement CLI arg parsing**

```rust
use clap::Parser;

#[derive(Parser)]
#[command(name = "virelai-editor", about = "Virelai Scene Editor")]
struct EditorCli {
    /// Path to project directory or project.toml
    #[arg(long)]
    project: Option<String>,
}
```

- [ ] **Step 2: Implement EditorApp struct**

The `EditorApp` struct holds all editor state and implements `winit::application::ApplicationHandler`:

```rust
struct EditorApp {
    // Window & GPU
    window: Option<Arc<Window>>,
    device: Option<wgpu::Device>,
    queue: Option<wgpu::Queue>,
    surface: Option<wgpu::Surface<'static>>,
    surface_config: Option<wgpu::SurfaceConfiguration>,

    // egui integration
    egui_ctx: egui::Context,
    egui_state: Option<egui_winit::State>,
    egui_renderer: Option<egui_wgpu::Renderer>,

    // Offscreen viewport texture
    viewport_texture: Option<wgpu::Texture>,
    viewport_texture_id: Option<egui::TextureId>,
    viewport_size: (u32, u32),

    // Editor state
    state: EditorState,
    project_context: Option<ProjectContext>,
    asset_catalog: Option<AssetCatalog>,
}
```

- [ ] **Step 3: Implement ApplicationHandler for EditorApp**

Key methods:
- `resumed()` -- create window, init wgpu device/surface, create egui_state + egui_renderer, load initial project/room
- `window_event()` -- pass events to egui_state, handle close request (dirty check), handle resize
- `about_to_wait()` -- request redraw for continuous rendering

The redraw handler (in `window_event` for `RedrawRequested`):
1. Begin egui frame via `egui_state.take_egui_input()`
2. Call editor panel layout functions (scene tree, viewport, inspector, bottom tabs)
3. End egui frame, get paint jobs
4. Render viewport scene to offscreen texture
5. Render egui to surface
6. Present

**IMPORTANT:** The standard egui-wgpu offscreen rendering pattern:
1. Create a wgpu texture with `TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING`
2. Render the game scene to that texture using a wgpu render pass
3. Register the texture with egui via `egui_wgpu::Renderer::register_native_texture()`
4. Display it as an `egui::Image` in the center panel
5. The implementer MUST check egui-wgpu's API for the exact texture registration method -- it has changed across versions

- [ ] **Step 4: Implement main() with event loop**

```rust
fn main() {
    env_logger::init();
    let cli = EditorCli::parse();

    let event_loop = winit::event_loop::EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = EditorApp::new(cli.project);
    event_loop.run_app(&mut app).unwrap();
}
```

- [ ] **Step 5: Compile-check and manual test**

Run `cargo run -p virelai_editor_bin` and verify a window opens with the egui context rendering (even if panels are empty). The window title should be "Virelai Scene Editor".

---

### Task 11: Viewport Rendering

**Files:**
- Modify: `crates/virelai_editor/src/viewport.rs`
- Modify: `crates/virelai_editor_bin/src/main.rs`

- [ ] **Step 1: Create offscreen wgpu render target**

In `EditorApp::resumed()` or a dedicated method, create the offscreen texture:
```rust
fn create_viewport_texture(device: &wgpu::Device, width: u32, height: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("editor_viewport"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Bgra8UnormSrgb, // match surface format
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}
```

Register with egui-wgpu after creation. Recreate when viewport panel resizes.

- [ ] **Step 2: Render room background to offscreen texture**

Each frame, before the egui render:
1. Create a wgpu render pass targeting the offscreen texture view
2. Clear with the room's `background_color`
3. If room layers have loaded textures, draw them as quads (reuse the engine's vertex/pipeline approach or a simplified version)

For initial implementation, just clear with the room's background color. Layer rendering can use the existing Renderer if refactored to accept a target texture view, or use a simplified quad pipeline. The implementer should decide the simplest approach.

- [ ] **Step 3: Display offscreen texture in egui CentralPanel**

In the center panel layout:
```rust
egui::CentralPanel::default().show(ctx, |ui| {
    // Toolbar at top
    ui.horizontal(|ui| { /* mode buttons, grid toggle, zoom */ });
    ui.separator();

    // Viewport image
    if let Some(tex_id) = self.viewport_texture_id {
        let available = ui.available_size();
        let response = ui.allocate_response(available, egui::Sense::click_and_drag());
        let rect = response.rect;

        // Draw the viewport texture
        ui.painter().image(tex_id, rect, egui::Rect::from_min_max(
            egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)
        ), egui::Color32::WHITE);
    }
});
```

- [ ] **Step 4: Camera pan and zoom**

- Middle-mouse-drag (or Ctrl+drag): pan the camera by adjusting `state.camera_offset`
- Scroll wheel: adjust `state.zoom_level` (clamp to 0.25..=4.0)
- Display current zoom in the toolbar

These modify `EditorState.camera_offset` and `EditorState.zoom_level`, which feed into the coordinate conversion functions (Task 8).

- [ ] **Step 5: Optional grid rendering**

When `state.grid_visible` is true, draw grid lines via egui `Painter` on top of the viewport image. Grid spacing is `state.grid_size * state.zoom_level` pixels.

---

### Task 12: Viewport Overlays (egui Painter)

**Files:**
- Modify: `crates/virelai_editor/src/viewport.rs` or a new `overlays.rs`
- Modify: `crates/virelai_editor_bin/src/main.rs` (call overlay drawing in redraw)

The editor overlays are drawn via egui's `Painter` API on top of the viewport image, NOT via the wgpu renderer. This keeps overlays crisp at all zoom levels and avoids needing to manage debug textures.

- [ ] **Step 1: Draw hotspot regions**

Semi-transparent green rects for each hotspot, using `painter.rect_filled()`:
```rust
fn draw_editor_overlays(painter: &egui::Painter, room: &RoomDef, state: &EditorState, viewport_rect: egui::Rect) {
    let vp_offset = (viewport_rect.min.x, viewport_rect.min.y);
    let zoom = state.zoom_level;
    let cam = (state.camera_offset.x, state.camera_offset.y);

    if state.show_hotspots {
        for h in &room.hotspots {
            let min = world_to_screen((h.region.0, h.region.1), vp_offset, zoom, cam);
            let max = world_to_screen((h.region.0 + h.region.2, h.region.1 + h.region.3), vp_offset, zoom, cam);
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(min.0, min.1), egui::pos2(max.0, max.1)),
                0.0,
                egui::Color32::from_rgba_unmultiplied(0, 200, 0, 100),
            );
            // Label
            painter.text(egui::pos2(min.0 + 2.0, min.1 + 2.0), egui::Align2::LEFT_TOP,
                &h.id, egui::FontId::monospace(11.0), egui::Color32::WHITE);
        }
    }
    // ... similar for walk areas, exits, walkbehinds
}
```

- [ ] **Step 2: Draw walk area edges**

Cyan dotted lines between polygon vertices. Use `painter.line_segment()` for each edge:
```rust
if state.show_walkareas {
    for wa in &room.walk_areas {
        let pts: Vec<_> = wa.polygon.iter()
            .map(|&(x, y)| world_to_screen((x, y), vp_offset, zoom, cam))
            .map(|(x, y)| egui::pos2(x, y))
            .collect();
        for i in 0..pts.len() {
            let j = (i + 1) % pts.len();
            painter.line_segment([pts[i], pts[j]],
                egui::Stroke::new(1.5, egui::Color32::from_rgb(0, 255, 255)));
        }
    }
}
```

- [ ] **Step 3: Draw exit zones**

Semi-transparent orange rects, with target room label.

- [ ] **Step 4: Draw walk-to markers**

Yellow cross at each hotspot's `walk_to` position (two small crossing lines).

- [ ] **Step 5: Draw selection handles**

When `state.selected_entity` is set, draw blue corner squares at the bounding rect corners of the selected entity. Each handle is ~6x6 pixels.

- [ ] **Step 6: Draw walkbehind positions**

Small marker at each walkbehind's position, with baseline_y line drawn as a horizontal dashed line.

---

### Task 13: Scene Tree Panel

**Files:**
- Modify: `crates/virelai_editor/src/panels/scene_tree.rs`

- [ ] **Step 1: Implement scene tree panel**

```rust
pub fn show_scene_tree(ui: &mut egui::Ui, state: &mut EditorState) {
    let Some(room) = &state.current_room else {
        ui.label("No room loaded");
        return;
    };

    egui::SidePanel::left("scene_tree").default_width(200.0).show_inside(ui, |ui| {
        ui.heading(&room.id);

        // Layers section
        egui::CollapsingHeader::new(format!("Layers ({})", room.layers.len()))
            .default_open(true)
            .show(ui, |ui| {
                for (i, layer) in room.layers.iter().enumerate() {
                    let selected = state.selected_entity == Some(SelectedEntity::Layer(i));
                    if ui.selectable_label(selected, format!("[{}] {}", i, &layer.image)).clicked() {
                        state.selected_entity = Some(SelectedEntity::Layer(i));
                    }
                }
            });

        // Hotspots section
        egui::CollapsingHeader::new(format!("Hotspots ({})", room.hotspots.len()))
            .default_open(true)
            .show(ui, |ui| {
                for h in &room.hotspots {
                    let selected = state.selected_entity == Some(SelectedEntity::Hotspot(h.id.clone()));
                    if ui.selectable_label(selected, &h.id).clicked() {
                        state.selected_entity = Some(SelectedEntity::Hotspot(h.id.clone()));
                    }
                }
            });

        // Walk Areas, Exits, Walkbehinds -- same pattern
    });
}
```

Note: The implementer should use `SidePanel::left()` at the top-level egui layout, not `show_inside`. Adjust based on actual egui API at implementation time.

- [ ] **Step 2: Add right-click context menu**

Each tree item gets a context menu via `response.context_menu()`:
- **Delete** -- creates DeleteHotspot/DeleteWalkArea/DeleteExit EditCommand via undo system
- **Duplicate** -- creates DuplicateEntity EditCommand
- **Rename** -- opens inline text edit, creates RenameEntity EditCommand on confirm

- [ ] **Step 3: Verify tree updates reflect EditorState changes**

Manual test: select entity in tree, verify `state.selected_entity` updates. Add/delete entities, verify tree refreshes.

---

### Task 14: Inspector Panel

**Files:**
- Modify: `crates/virelai_editor/src/panels/inspector.rs`

- [ ] **Step 1: Implement inspector panel layout**

```rust
pub fn show_inspector(ui: &mut egui::Ui, state: &mut EditorState) {
    let Some(ref selected) = state.selected_entity else {
        ui.label("Nothing selected");
        return;
    };

    let Some(_room) = &state.current_room else { return; };

    match selected {
        SelectedEntity::Hotspot(id) => show_hotspot_inspector(ui, state, id),
        SelectedEntity::WalkArea(id) => show_walkarea_inspector(ui, state, id),
        SelectedEntity::Exit(id) => show_exit_inspector(ui, state, id),
        SelectedEntity::Layer(idx) => show_layer_inspector(ui, state, *idx),
        SelectedEntity::Walkbehind(image) => show_walkbehind_inspector(ui, state, image),
    }
}
```

- [ ] **Step 2: Implement hotspot inspector**

Show editable fields for: id, name, region (x/y/w/h), walk_to (optional x/y), actions (key-value editor), dialog_ref, pickup_item, visible_when (tag list), interactable_when (tag list).

**Pattern for undoable changes:** When a text field loses focus (or on Enter), compare old and new value. If different, create a `ModifyStringField` EditCommand and push through `UndoHistory::apply(&mut state.undo_history, cmd, room)` using borrow-splitting (borrow `state.current_room` and `state.undo_history` as separate fields).

```rust
fn show_hotspot_inspector(ui: &mut egui::Ui, state: &mut EditorState, id: &str) {
    // Read current values from the room (immutable borrow)
    let (current_name,) = {
        let room = state.current_room.as_ref().unwrap();
        let Some(hotspot) = room.hotspots.iter().find(|h| h.id == *id) else { return; };
        (hotspot.name.clone(),)
    };

    ui.heading("Hotspot");
    ui.separator();

    // Name field (undoable)
    let mut name = current_name.clone();
    ui.horizontal(|ui| {
        ui.label("Name:");
        if ui.text_edit_singleline(&mut name).lost_focus() && name != current_name {
            let cmd = EditCommand::ModifyStringField {
                entity: SelectedEntity::Hotspot(id.to_string()),
                field: "name",
                old_value: current_name.clone(),
                new_value: name,
            };
            // Borrow-split: current_room and undo_history are separate fields
            if let Some(room) = &mut state.current_room {
                UndoHistory::apply(&mut state.undo_history, cmd, room);
            }
            state.dirty = true;
        }
    });

    // Region fields (x, y, w, h)
    // ... similar pattern with ModifyRegion command

    // Walk-to (optional)
    // ... ModifyWalkTo command

    // Actions key-value editor
    // ... ModifyActions command

    // Dialog ref, pickup item (dropdowns)
    // ... ModifyOptionalStringField commands

    // Tag lists (visible_when, interactable_when)
    // ... ModifyStringVec commands
}
```

- [ ] **Step 3: Implement walk area inspector**

Fields: id, polygon vertices (list with add/remove vertex buttons). Uses AddWalkAreaVertex/DeleteWalkAreaVertex commands.

- [ ] **Step 4: Implement exit inspector**

Fields: id, target_room (dropdown from known rooms via asset catalog), region (x/y/w/h), transition.

- [ ] **Step 5: Implement layer inspector**

Fields: image (file picker from asset browser), scroll_factor (drag value or slider, 0.0..2.0), depth (drag value or slider).

- [ ] **Step 6: Implement walkbehind inspector**

Fields: image, position (x/y), baseline_y (slider).

---

### Task 15: Viewport Interaction -- Select & Move

**Files:**
- Modify: `crates/virelai_editor/src/interaction.rs`
- Modify: `crates/virelai_editor_bin/src/main.rs` (wire up input handling)

- [ ] **Step 1: Select mode -- click to select**

In the viewport's `egui::Response`, handle left-click:
1. Convert click position to world coords via `screen_to_world()`
2. Call `entity_at_point()` to find entity under cursor
3. Set `state.selected_entity`

- [ ] **Step 2: Select mode -- drag to move**

When an entity is selected and user drags:
1. Track drag start position
2. On drag release, calculate delta in world coords
3. Create `MoveEntity` EditCommand with old/new positions
4. Apply through undo system

- [ ] **Step 3: Hotspot/Exit creation mode**

When `state.mode == PlaceHotspot` or `PlaceExit`:
1. Left-click: record start position in `state.drawing_rect`
2. Drag: show preview rect in overlay
3. Release: create `AddHotspot` or `AddExit` EditCommand with the rect
4. Switch back to Select mode

- [ ] **Step 4: Walk Area creation mode**

When `state.mode == EditWalkArea`:
1. Left-click: add vertex to `state.drawing_polygon`
2. Show preview polygon edges in overlay
3. Right-click: close polygon, create `AddWalkArea` EditCommand
4. Switch back to Select mode

- [ ] **Step 5: Walkbehind placement mode**

When `state.mode == PlaceWalkbehind`:
1. Left-click: place walkbehind at world position
2. Create `AddWalkbehind` EditCommand
3. Switch back to Select mode

- [ ] **Step 6: Snap to grid**

When `state.snap_to_grid` is true, snap all placed/moved positions to `state.grid_size` intervals:
```rust
fn snap(value: f32, grid: f32) -> f32 {
    (value / grid).round() * grid
}
```

---

### Task 16: Bottom Tabs

**Files:**
- Modify: `crates/virelai_editor/src/panels/console_tab.rs`
- Modify: `crates/virelai_editor/src/panels/asset_browser.rs`
- Modify: `crates/virelai_editor/src/panels/anim_preview.rs`
- Modify: `crates/virelai_editor/src/panels/dialog_graph.rs`

- [ ] **Step 1: Bottom panel container**

Use `egui::TopBottomPanel::bottom()` with a fixed height of ~200px. Tab bar at top selects `state.active_tab`:

```rust
egui::TopBottomPanel::bottom("bottom_tabs").default_height(200.0).show(ctx, |ui| {
    ui.horizontal(|ui| {
        ui.selectable_value(&mut state.active_tab, BottomTab::Console, "Console");
        ui.selectable_value(&mut state.active_tab, BottomTab::AssetBrowser, "Assets");
        ui.selectable_value(&mut state.active_tab, BottomTab::AnimationPreview, "Animation");
        ui.selectable_value(&mut state.active_tab, BottomTab::DialogGraph, "Dialog Graph");
    });
    ui.separator();

    match state.active_tab {
        BottomTab::Console => show_console_tab(ui, state),
        BottomTab::AssetBrowser => show_asset_browser(ui, state, catalog),
        BottomTab::AnimationPreview => show_anim_preview(ui, state),
        BottomTab::DialogGraph => show_dialog_graph(ui, state),
    }
});
```

- [ ] **Step 2: Console tab**

Simple text input + output. Reuse `virelai_debug::console::DebugConsole` concepts with a limited command set (help, rooms, open <room>, clear). Display output in a scrollable text area.

```rust
pub fn show_console_tab(ui: &mut egui::Ui, state: &mut EditorState) {
    // Scrollable output area
    egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
        for line in &state.console_output {
            ui.monospace(line);
        }
    });
    // Input line
    let response = ui.text_edit_singleline(&mut state.console_input);
    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        // Parse and execute command, push result to state.console_output
        state.console_input.clear();
    }
}
```

- [ ] **Step 3: Asset Browser tab**

Grid of project assets from `AssetCatalog`, filtered by type. Each asset shows its relative path. Textures could show a small thumbnail (if loaded). Click to select for inspector assignment. Double-click room file to open.

```rust
pub fn show_asset_browser(ui: &mut egui::Ui, state: &mut EditorState, catalog: &AssetCatalog) {
    // Filter buttons
    ui.horizontal(|ui| {
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::Texture, "Textures");
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::Room, "Rooms");
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::Dialog, "Dialogs");
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::Audio, "Audio");
    });

    // Asset list
    egui::ScrollArea::vertical().show(ui, |ui| {
        for entry in catalog.list(state.asset_browser_filter) {
            let selected = state.selected_asset.as_deref() == Some(&entry.relative_path);
            let response = ui.selectable_label(selected, &entry.relative_path);
            if response.clicked() {
                state.selected_asset = Some(entry.relative_path.clone());
            }
            if response.double_clicked() && entry.asset_type == AssetType::Room {
                // Open this room
            }
        }
    });
}
```

- [ ] **Step 4: Animation Preview tab**

Load a sprite sheet texture, specify grid cell size, play/pause/step through frames.

```rust
pub fn show_anim_preview(ui: &mut egui::Ui, state: &mut EditorState) {
    ui.horizontal(|ui| {
        ui.label("Sheet:");
        // Text field or file picker for sprite sheet path
        ui.label("Cell W:");
        ui.add(egui::DragValue::new(&mut state.anim_cell_width).range(1..=512));
        ui.label("H:");
        ui.add(egui::DragValue::new(&mut state.anim_cell_height).range(1..=512));
    });
    ui.horizontal(|ui| {
        if ui.button(if state.anim_playing { "Pause" } else { "Play" }).clicked() {
            state.anim_playing = !state.anim_playing;
        }
        if ui.button("Step").clicked() {
            state.anim_current_frame += 1;
        }
        ui.label(format!("Frame: {}", state.anim_current_frame));
        ui.label("FPS:");
        ui.add(egui::DragValue::new(&mut state.anim_frame_rate).range(1.0..=60.0));
    });
    // Display current frame (if sheet loaded, show the frame sub-region)
}
```

Uses `virelai_anim::sprite_sheet::SpriteSheet::from_grid()` to partition the texture.

- [ ] **Step 5: Dialog Graph tab**

Parse a `DialogFile` from TOML. Display nodes as colored boxes with edges.

```rust
pub fn show_dialog_graph(ui: &mut egui::Ui, state: &mut EditorState) {
    // File selector for dialog TOML
    // Parse DialogFile from selected file

    // Render graph using egui Painter
    // Each DialogNode becomes a box:
    //   Say = blue, Choice = green, Ai = purple
    //   Box text: node.id + first 30 chars of node.text
    // Edges:
    //   node.next -> solid arrow to next node
    //   choice.next -> dashed arrow to target
    // Pan: middle-drag adjusts state.dialog_graph_offset
    // Zoom: scroll wheel adjusts state.dialog_graph_zoom

    // Layout algorithm: simple top-to-bottom with fixed spacing
    // Node positions computed from index * vertical_spacing
}
```

Uses `virelai_dialog::dialog::{DialogFile, NodeType}` for parsing. Node box colors: `NodeType::Say` = blue (`Color32::from_rgb(80, 120, 200)`), `NodeType::Choice` = green (`Color32::from_rgb(80, 180, 80)`), `NodeType::Ai` = purple (`Color32::from_rgb(150, 80, 200)`).

---

### Task 17: Menu Bar & Play Button

**Files:**
- Modify: `crates/virelai_editor_bin/src/main.rs`
- Modify: `crates/virelai_editor/src/panels/toolbar.rs`

- [ ] **Step 1: Add menu bar**

```rust
egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
    egui::menu::bar(ui, |ui| {
        ui.menu_button("File", |ui| {
            if ui.button("New Room").clicked() {
                // Prompt for room ID, create via new_room(), set as current
                ui.close_menu();
            }
            if ui.button("Open Room...").clicked() {
                // Show room list from asset catalog
                ui.close_menu();
            }
            if ui.button("Save (Ctrl+S)").clicked() {
                // save_room() to current_room_path
                ui.close_menu();
            }
            if ui.button("Save As...").clicked() {
                // Prompt for new path, save_room()
                ui.close_menu();
            }
        });
        ui.menu_button("Edit", |ui| {
            let can_undo = state.undo_history.can_undo();
            let can_redo = state.undo_history.can_redo();
            if ui.add_enabled(can_undo, egui::Button::new("Undo (Ctrl+Z)")).clicked() {
                if let Some(room) = &mut state.current_room {
                    UndoHistory::undo(&mut state.undo_history, room);
                    state.dirty = true;
                }
                ui.close_menu();
            }
            if ui.add_enabled(can_redo, egui::Button::new("Redo (Ctrl+Y)")).clicked() {
                if let Some(room) = &mut state.current_room {
                    UndoHistory::redo(&mut state.undo_history, room);
                    state.dirty = true;
                }
                ui.close_menu();
            }
        });
    });
});
```

- [ ] **Step 2: Handle keyboard shortcuts**

In the egui input handling:
```rust
if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z)) {
    // Undo
}
if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Y)) {
    // Redo
}
if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
    // Save
}
```

Also handle Ctrl+Shift+Z as alternative redo.

- [ ] **Step 3: Play button in toolbar**

Add a play button in the toolbar area:
```rust
if ui.button("Play").clicked() {
    // Save current room first if dirty
    // Spawn: virelai run --project <path>
    let project_path = state.current_room_path.as_ref()
        .and_then(|p| p.parent())
        .unwrap_or_else(|| std::path::Path::new("."));
    std::process::Command::new("cargo")
        .args(["run", "--", "run", "--project", &project_path.display().to_string()])
        .spawn()
        .ok();
}
```

The editor continues running while the game plays. Saving in the editor triggers hot-reload in the game via FileWatcher (Phase 5).

- [ ] **Step 4: Dirty tracking and close prompt**

On window close request:
```rust
if state.dirty {
    // Show egui modal: "Unsaved changes. Save before closing?"
    // Options: Save & Close, Discard, Cancel
    // If Cancel, do not close
}
```

Use `egui::Window::new("Unsaved Changes").modal(true)` for the dialog.

---

### Task 18: Final Verification

- [ ] **Step 1: `cargo test --workspace`**

Run all tests. Fix any failures.

- [ ] **Step 2: `cargo clippy --workspace -- -D warnings`**

Fix all clippy warnings.

- [ ] **Step 3: Manual testing checklist**

Verify each of the following works:

- `cargo run -p virelai_editor_bin` opens the editor window
- Scene tree shows room contents after loading a room
- Click entity in tree -> highlights in viewport + populates inspector
- Edit hotspot name in inspector -> tree updates
- Draw new hotspot in viewport (PlaceHotspot mode) -> appears in tree
- Draw walk area polygon -> vertices shown in inspector
- Draw exit zone -> target room editable in inspector
- Ctrl+Z undoes last edit, Ctrl+Y redoes
- Ctrl+S saves room to disk
- File -> Open Room loads a different room
- File -> New Room creates blank room
- Play button launches the game
- Pan viewport with middle-drag
- Zoom viewport with scroll wheel
- Grid toggle and snap-to-grid work
- Asset browser lists project files
- Animation preview plays sprite frames
- Dialog graph shows node flowchart
- Close with unsaved changes shows prompt

- [ ] **Step 4: Commit final state**
