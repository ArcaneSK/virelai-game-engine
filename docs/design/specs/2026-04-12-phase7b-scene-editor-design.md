# Phase 7b: Scene Editor — Design Specification

**Date:** 2026-04-12
**Status:** Draft
**Depends on:** Phase 5 (Project & Assets), Phase 7a (Debug Overlay)

## Overview

Phase 7b adds a standalone scene editor to the Virelai engine. A new `virelai_editor` crate provides a full-featured room editing application built on egui, with a wgpu-rendered viewport for pixel-perfect room preview. The editor loads rooms from RON files, allows visual editing of hotspots, walk areas, exits, and layers, and saves changes back to RON. An undo/redo system tracks all edits. Bottom tabs provide an asset browser, animation preview, dialog graph visualization, and console.

**Milestone:** `virelai editor` opens a standalone application. Four-panel layout: scene tree (left), viewport (center), inspector (right), tabbed bottom panel. Load rooms, visually edit hotspots/walk areas/exits, save to RON. Undo/redo with Ctrl+Z/Y. Play button launches game with hot reload. Asset browser, animation preview, dialog graph (read-only).

**Architecture:** Separate binary target (`virelai editor` CLI subcommand). egui owns the window and renders all UI panels. Center viewport uses a wgpu offscreen render target (reusing the engine's `Renderer`) displayed as an egui texture. Editor overlays drawn via egui's `Painter`. Room data loaded/saved as RON via serde.

---

## 1. Editor Application Structure

**Separate binary target** in the workspace — `src/bin/editor.rs`. Invoked via `virelai editor` CLI subcommand (added to existing clap commands).

**Application lifecycle:**
1. Parse CLI args (`--project` flag)
2. Discover `project.toml`, load `ProjectContext`
3. Scan `AssetCatalog`
4. Create winit window + wgpu instance
5. Initialize egui (egui-winit + egui-wgpu)
6. Create offscreen `Renderer` for viewport rendering
7. Load initial room (project's `start_room` or first room in catalog)
8. Enter editor event loop: handle input → update state → render egui + viewport → present

**New crate:** `virelai_editor` provides editor logic (state, panels, commands, undo). The binary target ties everything together.

**Dependencies:**
- `egui` — UI framework
- `egui-wgpu` — wgpu backend for egui rendering
- `egui-winit` — winit event integration
- `virelai_core` — Vector2, Color, Rect
- `virelai_render` — Renderer, Camera2D, DrawCommand, BitmapFont
- `virelai_project` — ProjectContext, config
- `virelai_asset` — AssetCatalog
- `virelai_debug` — reuse overlay render functions
- `virelai_dialog` — DialogFile parsing for dialog graph
- `virelai_anim` — SpriteSheet for animation preview
- `ron`, `serde` — room file I/O

---

## 2. Panel Layout

```
+------------------+-------------------------+------------------+
|                  |        Toolbar           |                  |
|   Scene Tree     +-------------------------+    Inspector     |
|   (left, 200px)  |                         |   (right, 280px) |
|                  |       Viewport           |                  |
|   - Layers       |    (center, fill)        |   - Properties   |
|   - Hotspots     |                         |   - Actions      |
|   - Walk Areas   |   wgpu offscreen         |   - Conditions   |
|   - Exits        |   + egui overlays        |                  |
|   - Walkbehinds  |                         |                  |
|                  |                         |                  |
+------------------+-------------------------+------------------+
|                    Bottom Tabs (height 200px)                  |
|  [Console] [Asset Browser] [Anim Preview] [Dialog Graph]      |
+---------------------------------------------------------------+
```

### Scene Tree (left panel)

- Collapsible tree: Room ID at root, then categories (Layers, Hotspots, Walk Areas, Exits, Walkbehinds)
- Each entity listed by ID/name
- Click to select → highlights in viewport + populates inspector
- Right-click for context menu (Delete, Duplicate, Rename)
- Drag to reorder within category

### Viewport (center panel)

- Room background rendered via wgpu `Renderer` to an offscreen texture
- egui displays the texture as an `egui::Image`, scaled by zoom level
- Pan with middle-mouse-drag or Ctrl+drag
- Zoom with scroll wheel
- Toolbar row above: mode buttons (Select, Hotspot, Walk Area, Exit), grid toggle, zoom display
- Editor overlays drawn via egui `Painter`: selection handles, hotspot rects, walk area edges, exit zones, walk-to markers, grid

### Inspector (right panel)

Shows properties of selected entity. Changes apply immediately to in-memory `RoomDef` (marks dirty).

- **Hotspot:** id, name, region (x/y/w/h), walk_to, actions (key-value editor), dialog_ref (dropdown), pickup_item (dropdown), visible_when (tag list), interactable_when (tag list)
- **Walk Area:** id, polygon vertices (editable list with add/remove)
- **Exit:** id, target_room (dropdown from known rooms), region (x/y/w/h), transition type
- **Layer:** image path (file picker from asset browser), scroll_factor (slider), depth (slider)
- **Walkbehind:** image path, position (x/y), baseline_y (slider)

### Bottom Tabs

- **Console** — text input/output for editor commands (help, reload, rooms, open, clear)
- **Asset Browser** — grid of project assets filtered by type, thumbnails for textures, click to select for inspector assignment, double-click room to open
- **Animation Preview** — load sprite sheet, specify grid cell size, play/pause/step, frame rate slider
- **Dialog Graph** — parse dialog TOML, display nodes as flowchart boxes with edges. Read-only. Pan/zoom. Graph topology extracted from DialogFile: each `DialogNode` becomes a box. Edges are drawn for: `node.next` (solid arrow to next node ID) and each `choice.next` in `node.choices` (dashed arrow to choice target). Box color: Say=blue, Choice=green, Ai=purple. Box text shows `node.id` and first 30 characters of `node.text`.

---

## 3. Viewport Rendering & Interaction

### Offscreen wgpu Rendering

The editor creates its own `Renderer` instance. Each frame:
1. Renderer draws room background (solid color or layer images)
2. Renderer draws parallax layers (if any)
3. Renderer renders to an offscreen wgpu texture
4. Offscreen texture registered as `egui::TextureId` via egui-wgpu
5. egui center panel draws the texture as `egui::Image`, scaled by zoom
6. egui `Painter` draws overlays on top

### Coordinate Spaces

- **Screen space** — egui pixel coordinates (mouse position)
- **Viewport space** — position within the egui image widget (accounts for panel offsets)
- **World space** — room coordinates (what RoomDef uses)

Conversion: `world = (viewport_pos / zoom) + camera_offset`

### Edit Modes

| Mode | Left-click | Left-drag | Right-click |
|------|-----------|-----------|-------------|
| Select | Select entity under cursor | Move selected entity | Context menu (Delete, Duplicate) |
| Hotspot | Start drawing new hotspot rect | Drag to size rect | Cancel |
| Walk Area | Add vertex to current polygon | — | Close polygon (finish) |
| Exit | Start drawing new exit rect | Drag to size rect | Cancel |
| Walkbehind | Click to place walkbehind origin | Drag to set width (height from inspector) | Cancel |

### Selection Handles

When an entity is selected, blue corner squares appear at the bounding rect corners. Dragging a handle resizes the entity.

### Snap to Grid

Optional (toggled in toolbar). When active, positions and sizes snap to grid intervals (default 8px, matching walk grid cell size).

### Overlay Colors

- Hotspot regions: semi-transparent green
- Walk area edges: cyan dotted lines
- Exit zones: semi-transparent orange
- Walk-to markers: yellow cross
- Selection handles: solid blue squares
- Grid: light gray lines

---

## 4. Undo/Redo System

Command pattern. Every edit creates a reversible `EditCommand`.

### EditCommand Enum

```
EditCommand {
    MoveEntity { entity, old_pos, new_pos },
    ResizeEntity { entity, old_rect, new_rect },
    AddHotspot { index, hotspot },
    DeleteHotspot { index, hotspot },
    AddWalkArea { index, walk_area },
    DeleteWalkArea { index, walk_area },
    AddExit { index, exit },
    DeleteExit { index, exit },
    ModifyStringField { entity: SelectedEntity, field: &'static str, old_value: String, new_value: String },
    ModifyFloatField { entity: SelectedEntity, field: &'static str, old_value: f32, new_value: f32 },
    ModifyOptionalStringField { entity: SelectedEntity, field: &'static str, old_value: Option<String>, new_value: Option<String> },
    ModifyRegion { entity: SelectedEntity, old_region: (f32,f32,f32,f32), new_region: (f32,f32,f32,f32) },
    ModifyWalkTo { entity: SelectedEntity, old_value: Option<(f32,f32)>, new_value: Option<(f32,f32)> },
    ModifyStringVec { entity: SelectedEntity, field: &'static str, old_value: Vec<String>, new_value: Vec<String> },
    ModifyActions { entity: SelectedEntity, old_actions: HashMap<String,String>, new_actions: HashMap<String,String> },
    AddWalkAreaVertex { area_index, vertex_index, vertex },
    DeleteWalkAreaVertex { area_index, vertex_index, vertex },
    AddWalkbehind { id: String, walkbehind: WalkbehindDef },
    DeleteWalkbehind { id: String, walkbehind: WalkbehindDef },
    AddLayer { index: usize, layer: LayerDef },
    DeleteLayer { index: usize, layer: LayerDef },
    ReorderLayer { old_index: usize, new_index: usize },
    RenameEntity { entity: SelectedEntity, old_id: String, new_id: String },
    DuplicateEntity { entity: SelectedEntity, new_id: String, duplicated_data: DuplicatedEntity },
}
```

`entity: SelectedEntity` uses the `SelectedEntity` enum defined in Section 6, which identifies entities by String ID (not index) to avoid index invalidation when entities are added or deleted. Lookups go through `room.hotspots.iter().find(|h| h.id == id)` etc.

`DuplicatedEntity` is an enum matching the entity type, storing the full definition for undo:

```
enum DuplicatedEntity {
    Hotspot(HotspotDef),
    WalkArea(WalkAreaDef),
    Exit(ExitDef),
    Walkbehind(WalkbehindDef),
}
```

Note: Layers don't have IDs, so layer add/delete/reorder commands use positional index (ordering matters for depth). Layer add/delete is performed via the scene tree context menu, not a viewport edit mode.

### UndoHistory

```
UndoHistory {
    undo_stack: Vec<EditCommand>,
    redo_stack: Vec<EditCommand>,
}
```

- `apply(command, room)` — execute command, push to undo_stack, clear redo_stack
- `undo(room)` — pop from undo_stack, reverse, push to redo_stack
- `redo(room)` — pop from redo_stack, apply, push to undo_stack
- `Ctrl+Z` → undo, `Ctrl+Y` or `Ctrl+Shift+Z` → redo

### Dirty Tracking

Any command application marks the room as dirty. Saving clears the dirty flag. Closing with unsaved changes prompts "Save changes?"

---

## 5. File I/O & Project Integration

### Loading

- Discover `project.toml` (walk up from cwd or `--project` flag)
- Load `ProjectContext` for resolved paths
- Scan `AssetCatalog` for all project files
- List available rooms from catalog (`AssetType::Room`)
- Open project's `start_room` by default
- File → Open Room shows list from catalog

### Saving

- `RoomDef` and all sub-types need `Serialize` derive (currently only `Deserialize`). This is a change to `virelai_scene/src/room.rs`.
- Save uses `ron::ser::to_string_pretty()` for human-readable RON
- `Ctrl+S` saves to original path. File → Save As prompts for new path.

### Play Button

- Spawns `virelai run --project <path>` as a child process
- Editor continues running — user can edit while game is playing
- Save in editor → game hot-reloads via FileWatcher (Phase 5)

### New Room

- File → New Room creates blank RoomDef with defaults
- Prompts for room ID and save path (within rooms_dir)

---

## 6. Editor State

```
EditorState {
    // Room data
    current_room: Option<RoomDef>,
    current_room_path: Option<PathBuf>,
    dirty: bool,

    // Selection
    selected_entity: Option<SelectedEntity>,
    hover_entity: Option<SelectedEntity>,

    // Edit mode
    mode: EditMode,
    drawing_rect: Option<(Vector2, Vector2)>,  // for hotspot/exit creation
    drawing_polygon: Vec<(f32, f32)>,          // for walk area creation

    // Viewport
    camera_offset: Vector2,
    zoom_level: f32,
    grid_visible: bool,
    snap_to_grid: bool,
    grid_size: f32,

    // Overlay visibility
    show_hotspots: bool,
    show_walkareas: bool,
    show_exits: bool,
    show_walkbehinds: bool,

    // Undo
    undo_history: UndoHistory,

    // Bottom tabs
    active_tab: BottomTab,
    console: DebugConsole,
    asset_browser_filter: AssetType,
    selected_asset: Option<String>,

    // Animation preview
    anim_sheet_path: Option<String>,
    anim_cell_width: u32,
    anim_cell_height: u32,
    anim_frame_rate: f32,
    anim_playing: bool,
    anim_current_frame: usize,
    anim_elapsed: f32,

    // Dialog graph
    dialog_graph_path: Option<String>,
    dialog_graph_offset: Vector2,
    dialog_graph_zoom: f32,
}

enum SelectedEntity {
    Layer(String),      // layer image path (unique within room)
    Hotspot(String),    // hotspot.id
    WalkArea(String),   // walk_area.id
    Exit(String),       // exit.id
    Walkbehind(String), // walkbehind.image (unique within room)
}

enum EditMode {
    Select,
    PlaceHotspot,
    EditWalkArea,
    PlaceExit,
    PlaceWalkbehind,
}

enum BottomTab {
    Console,
    AssetBrowser,
    AnimationPreview,
    DialogGraph,
}
```

---

## 7. New Crate Dependencies

```toml
# Workspace root Cargo.toml additions:
virelai_editor = { path = "crates/virelai_editor" }
egui = "0.31"
egui-wgpu = "0.31"
egui-winit = "0.31"

# crates/virelai_editor/Cargo.toml
[dependencies]
virelai_core.workspace = true
virelai_scene.workspace = true
virelai_render.workspace = true
virelai_project.workspace = true
virelai_asset.workspace = true
virelai_debug.workspace = true
virelai_dialog.workspace = true
virelai_anim.workspace = true
egui.workspace = true
ron.workspace = true
serde.workspace = true
log.workspace = true
```

The editor binary target (`src/bin/editor.rs`) additionally depends on `egui-wgpu`, `egui-winit`, `winit`, `wgpu`, `pollster`.

Note: egui version should match the latest stable. The spec lists 0.31 but the implementer should check `cargo search egui` and use the actual latest version at implementation time.

---

## 8. File Structure

```
crates/
  virelai_editor/
    Cargo.toml
    src/
      lib.rs                 # Re-exports
      state.rs               # EditorState, SelectedEntity, EditMode, BottomTab
      undo.rs                # EditCommand, UndoHistory
      viewport.rs            # Offscreen rendering, coordinate conversion, overlays
      panels/
        mod.rs               # Panel module re-exports
        scene_tree.rs        # Left panel tree view
        inspector.rs         # Right panel property editor
        toolbar.rs           # Viewport toolbar (mode buttons, grid, zoom)
        console_tab.rs       # Bottom console tab
        asset_browser.rs     # Bottom asset browser tab
        anim_preview.rs      # Bottom animation preview tab
        dialog_graph.rs      # Bottom dialog graph tab
      io.rs                  # Room load/save, new room creation
      interaction.rs         # Viewport mouse/keyboard handling, entity hit testing
    tests/
      undo_test.rs           # Undo/redo command tests
      io_test.rs             # Room serialization round-trip tests
  virelai_scene/src/
    room.rs                  # Add Serialize derive to all room types
src/
  bin/
    editor.rs                # Editor binary entry point
  main.rs                    # Add "editor" CLI subcommand
```

---

## 9. Changes to Existing Crates

### virelai_scene — Add Serialize

All room types need `#[derive(Serialize)]` added alongside existing `Deserialize`:
- `RoomDef`, `LayerDef`, `WalkAreaDef`, `WalkbehindDef`, `HotspotDef`, `ExitDef`

This enables `ron::ser::to_string_pretty()` for saving.

### virelai_core — No changes

### virelai_render — Offscreen Rendering

Add `pub fn device(&self) -> &wgpu::Device` and `pub fn queue(&self) -> &wgpu::Queue` accessors to `Renderer`. The editor binary handles offscreen texture creation and egui integration directly using these accessors. This avoids adding egui awareness to virelai_render.

### src/main.rs — Editor Subcommand

Add `Editor { project: Option<String> }` variant to the `Commands` enum. In `main()`, route to editor binary or print a message directing the user to `cargo run --bin editor`.

---

## 10. Error Handling

- Room file parse error → show egui error dialog, keep previous room loaded
- Missing texture referenced by layer → show placeholder (magenta checkerboard)
- Save failure → show egui error dialog with message
- Missing project.toml → show file picker dialog to select project
- Asset catalog scan failure → log warning, show empty browser
- Dialog TOML parse error → show "Parse error" in dialog graph tab
- Sprite sheet load failure → show "Failed to load" in animation preview

---

## 11. Testing Strategy

**Unit tests (virelai_editor crate):**

`undo_test.rs`:
- Apply MoveEntity → entity position changed
- Undo MoveEntity → entity position restored
- Redo after undo → position changed again
- Multiple undos in sequence
- Redo stack cleared on new edit after undo
- AddHotspot/DeleteHotspot round-trip
- ModifyProperty round-trip

`io_test.rs`:
- RoomDef serialize → deserialize round-trip (RON)
- Save and reload produces identical RoomDef
- New room has correct defaults
- Empty room serializes/deserializes correctly

**Integration (manual testing):**
- `virelai editor` opens with test_project
- Scene tree shows room contents
- Click hotspot in tree → highlights in viewport + shows in inspector
- Edit hotspot name in inspector → tree updates
- Drag hotspot in viewport → position changes
- Draw new hotspot rect → appears in tree and inspector
- Draw walk area polygon → vertices shown in inspector
- Ctrl+Z undoes last edit
- Ctrl+S saves to disk
- Play button launches game
- Edit and save → game hot-reloads the room
- Asset browser shows project textures
- Animation preview plays sprite frames
- Dialog graph shows node flowchart
- Zoom and pan viewport
- Grid toggle and snap-to-grid
