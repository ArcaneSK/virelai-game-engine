# Phase 10: Multi-Project Workflow — Design Specification

**Date:** 2026-04-13
**Status:** Draft
**Depends on:** Phase 5 (Project & Assets), Phase 7b (Scene Editor)

## Overview

Phase 10 transforms the Virelai editor from a room-editing tool into a full project management hub. A new `virelai new` CLI command scaffolds complete game projects with starter content. The editor gains a Welcome screen for creating, opening, and browsing recent projects. The asset browser gains folder navigation with drag-and-drop (OS file import + internal asset assignment). A Project menu enables switching projects mid-session.

**Milestone:** `virelai new <name>` scaffolds a project with project.toml, directory structure, starter room, and locale file. Editor without `--project` shows Welcome screen with New Project, Recent Projects, and Open Project. Recent projects persisted at `~/.virelai/recent_projects.toml` (capped at 20). Asset browser has folder tree navigation, right-click folder management, OS file drop import, and internal drag-and-drop for asset assignment. Project menu for switching projects mid-session.

---

## 1. `virelai new` CLI Command

### Command

```
virelai new <name> [--template <template>]
```

`--template` is reserved for future use (starter templates like "basic", "demo"). For Phase 10, it's accepted but ignored — always scaffolds the minimal starter.

### What It Creates

```
<name>/
  project.toml              # Pre-filled with name, version 0.1.0, start_room = "start"
  data/
    rooms/
      start.ron             # Minimal starter room
    items/
  dialogs/
  art/
  audio/
  scripts/
  plugins/
  locales/
    en.toml                 # Starter UI string table
  saves/
```

### Starter Content

**project.toml:**
```toml
[project]
name = "<name>"
version = "0.1.0"
start_room = "start"

[display]
width = 1280
height = 720

[localization]
default_locale = "en"
supported_locales = ["en"]
```

**start.ron:**
```ron
(
    id: "start",
    background_color: (0.15, 0.15, 0.2, 1.0),
    layers: [],
    walk_areas: [
        (id: "main", polygon: [(100.0, 400.0), (1180.0, 400.0), (1180.0, 680.0), (100.0, 680.0)]),
    ],
    walkbehinds: [],
    hotspots: [],
    exits: [],
    music: None,
)
```

**en.toml:**
```toml
[ui]
inventory = "Inventory"
look = "Look"
take = "Take"
use_verb = "Use"
talk = "Talk"
```

### Implementation

A `scaffold_project(name: &str, parent_dir: &Path) -> Result<PathBuf, String>` function in `virelai_project`. Creates all directories, writes starter files, returns the project directory path. Called by both the CLI command and the editor's New Project dialog.

After scaffolding, the project is added to the recent projects list.

**Note:** The starter project.toml intentionally omits sections like `[audio]`, `[paths]`, `[menu_theme]`, `[ai]`, `[plugins]`, `[build]`, `[custom_settings]`. These all have `#[serde(default)]` on `ProjectConfig`, so the config is valid — omitted sections use engine defaults. This keeps the starter file minimal and approachable.

**Project name validation:** Names must be valid directory names. Reject names containing `/ \ : * ? " < > |` or names that are empty/whitespace-only. Names with spaces are allowed (the directory and TOML value both handle them).

**`virelai new` is a clap subcommand** added to the existing `Commands` enum in `src/main.rs`, consistent with `Run`, `Editor`, `Check`, `Build`, `Pack`.

---

## 2. Welcome Screen

### Editor Mode State Machine

```
enum EditorMode {
    Welcome,     // No project loaded
    Project,     // Project loaded, full editor UI
}
```

### Startup Flow

1. Editor binary parses `--project` CLI arg (add arg parsing to `virelai_editor_bin`)
2. If `--project` provided and valid → load project, start in `Project` mode
3. If no `--project` → start in `Welcome` mode, show welcome screen

### Welcome Screen Layout

egui `CentralPanel` with no side panels (scene tree, inspector hidden):

**Left section — New Project:**
- Text field for project name
- Optional path field (defaults to current working directory)
- "Create" button → calls `scaffold_project()`, loads the new project, transitions to `Project` mode

**Right section — Recent Projects:**
- List of recent projects sorted by last opened (newest first)
- Each entry shows: project name, path, relative time ("3 days ago", "1 week ago")
- Click a project → load it, transition to `Project` mode
- Missing projects shown grayed with "(missing)" label, not clickable
- Right-click → "Remove from list"

**Bottom — "Open Other..." button:**
- Uses the `rfd` (Rust File Dialog) crate to show a native OS file picker filtered to `*.toml`
- If `rfd` is unavailable or fails, falls back to a text input field
- On selection → load project, transition to `Project` mode

New dependency: `rfd = "0.15"` added to `virelai_editor_bin` (not workspace-wide).

### Transition to Project Mode

1. Load `ProjectContext` from project.toml
2. Scan `AssetCatalog`
3. Populate `EditorState` with project data
4. Add project to recent projects list, save list
5. Set `editor_mode = EditorMode::Project`
6. Show full editor UI (scene tree, viewport, inspector, bottom tabs)
7. Load start room or first room in catalog

---

## 3. Recent Projects Manager

### Storage

Persisted at `~/.virelai/recent_projects.toml`:

```toml
[[projects]]
name = "My Adventure"
path = "C:/Users/carna/Desktop/Projects/my-adventure/project.toml"
last_opened = "2026-04-13T14:30:00Z"

[[projects]]
name = "Test Game"
path = "C:/Users/carna/Desktop/Projects/test-game/project.toml"
last_opened = "2026-04-10T09:15:00Z"
```

### Types

```
RecentProject {
    name: String,
    path: String,           // absolute path to project.toml
    last_opened: String,    // ISO 8601 timestamp
}

RecentProjectsList {
    projects: Vec<RecentProject>,
}
```

### Methods

- `load() -> Self` — reads from `~/.virelai/recent_projects.toml`. Returns empty list if file missing or corrupt.
- `add(name, path)` — adds or updates entry (moves to top if exists). Caps at 20 entries.
- `remove(path)` — removes entry by path.
- `save() -> Result<(), String>` — writes to disk. Creates `~/.virelai/` dir if needed.
- `list() -> &[RecentProject]` — all entries, newest first.

### Where It Lives

New module: `crates/virelai_project/src/recent_projects.rs`. Not in the editor crate — the CLI `virelai new` also adds to recents.

### Home Directory

Use the `dirs` crate (`dirs::home_dir()`) for cross-platform home directory resolution. Add `dirs = "5"` to workspace dependencies.

---

## 4. Asset Browser Folder Navigation

### Two-Pane Layout

The asset browser bottom tab gains a split layout:

**Left pane — Folder tree:**
- Project root at top, all subdirectories as collapsible tree nodes
- Standard directories: `art/`, `audio/`, `data/`, `dialogs/`, `scripts/`, `plugins/`, `locales/`
- Subdirectories within these are also navigable
- Click a folder → right pane shows its contents
- Right-click context menu: New Folder, Rename, Delete (if empty)

**Right pane — File grid:**
- Shows files in the currently selected folder
- Breadcrumb path above the grid
- File entries show: icon (by extension type) + filename
- Click to select (for inspector field assignment)
- Double-click a room (.ron) → opens in viewport
- Right-click context menu: Rename, Delete, Move to folder

### OS File Drop (Drag from Explorer)

winit provides `WindowEvent::DroppedFile(PathBuf)` when a file is dragged from the OS file manager into the window.

On drop:
1. Determine target folder:
   - If asset browser is visible and a folder is selected → always copy into that folder (user chose the destination)
   - If asset browser not visible or no folder selected → auto-detect by extension:
     - `.png`, `.jpg`, `.webp` → `art/`
     - `.ogg`, `.wav`, `.mp3` → `audio/`
     - `.ron` → `data/rooms/`
     - `.py` → `scripts/`
     - `.toml` or unknown → rejected with log warning: "Drop into a specific folder to import this file"
2. Copy the file to the target folder (don't move — leave original intact)
3. Rescan the asset catalog
4. Show the new file in the browser
5. Log: `"Imported: guard_sprite.png → art/characters/"`

### Internal Drag (Between Editor Panels)

Drag an asset from the browser to an inspector field:
- Start drag: click and hold on a file in the grid
- While dragging: show a ghost label with the filename near cursor
- Inspector fields that accept the asset type highlight on hover
- On drop: set the field value to the asset's relative path (e.g., `"art/characters/guard.png"`)

**Type matching logic:** Each inspector field declares an accepted `AssetType`. The dragged file's extension is mapped to an `AssetType` (`.png` → Texture, `.toml` in dialogs/ → Dialog, `.toml` in items/ → Item, `.py` → Script). On hover, the field highlights only if the dragged asset's type matches the field's accepted type. If no match, the field does not highlight and drop does nothing.

Compatible fields:
- Layer `image` field ← Texture (`.png`)
- Hotspot `dialog_ref` field ← Dialog (`.toml` in dialogs/)
- Hotspot `pickup_item` field ← Item (`.toml` in items/)
- Hotspot `script_hooks` field ← Script (`.py`)

### EditorState Additions

```
current_folder: PathBuf,                    // currently viewed folder
folder_tree_expanded: HashSet<PathBuf>,     // which tree nodes are expanded
drag_payload: Option<String>,               // relative path of asset being dragged
```

---

## 5. Project Menu & Session Management

### New Menu

"Project" menu added to menu bar between File and Edit:

- **New Project...** → dialog with name field + create button (same as welcome screen)
- **Open Project...** → path input for project.toml
- **Recent Projects →** submenu listing recent projects, click to switch
- **Project Settings** → info panel showing name, version, path
- **Close Project** → return to Welcome screen

### Switching Projects

1. If current room has unsaved changes → prompt "Save changes before switching?"
2. Clear editor state (room, selection, undo history, viewport, asset catalog)
3. Load new `ProjectContext`
4. Rescan `AssetCatalog`
5. Update recent projects list
6. Load new project's start room
7. Update window title

### Window Title Format

- Welcome mode: `"Virelai Editor"`
- Project mode, clean: `"Virelai Editor — My Adventure — tavern.ron"`
- Project mode, dirty: `"Virelai Editor — My Adventure — tavern.ron *"`

### Editor CLI Arg Parsing

The main binary's `Commands::Editor { project }` already accepts `--project`. Currently it just prints a message directing users to `cargo run -p virelai_editor_bin`. Phase 10 changes this: the main binary should pass the `--project` value as a command-line argument when spawning or directing to the editor binary. The editor binary itself parses `--project` from `std::env::args()` (simple manual parsing — no need for clap in the editor binary since it only has one optional flag).

### EditorState Additions

```
editor_mode: EditorMode,
project_context: Option<ProjectContext>,
recent_projects: RecentProjectsList,
```

---

## 6. New Dependencies

```toml
# Workspace additions:
dirs = "5"   # cross-platform home directory resolution
```

No new crates created. All changes extend existing crates:
- `virelai_project` — scaffold_project(), RecentProjectsList
- `virelai_editor` — EditorMode, welcome screen state, folder navigation state
- `virelai_editor_bin` — welcome screen UI, project menu, CLI arg parsing, OS file drop handling

---

## 7. File Structure

```
crates/
  virelai_project/src/
    scaffold.rs             # NEW: scaffold_project() function
    recent_projects.rs      # NEW: RecentProjectsList
    lib.rs                  # Add new module exports
  virelai_editor/src/
    state.rs                # Add EditorMode, folder nav fields, project context
    welcome_screen.rs       # NEW: welcome screen UI functions
    panels/
      asset_browser.rs      # Extend: folder tree + file grid + drag-and-drop
  virelai_editor_bin/src/
    main.rs                 # Add: --project CLI arg, welcome/project mode routing,
                            #       project menu, OS file drop handler, window title
src/
  main.rs                   # Add: New { name, template } command
```

---

## 8. Error Handling

| Failure | Response |
|---------|----------|
| `virelai new` target directory already exists | Error: "Directory '<name>' already exists" |
| `virelai new` can't create directory | Error with OS message |
| Recent projects file corrupt | Log warning, start with empty list |
| Recent project path doesn't exist | Show grayed "(missing)" in list, not clickable |
| Open project.toml invalid | Show error dialog in editor, stay on welcome screen |
| Start room not found in catalog | Open editor with empty viewport, show warning: "Start room '<id>' not found. Create it or change start_room in project.toml." |
| OS file drop unsupported extension | Log warning: "Unknown file type: .xyz — skipped" |
| OS file drop copy fails | Show error in editor status bar |
| Internal drag to incompatible field | No highlight, drop does nothing |
| Switch project with unsaved changes | Prompt: Save / Discard / Cancel |

---

## 9. Testing Strategy

**Unit tests:**

`virelai_project` (scaffold):
- scaffold_project creates all directories
- scaffold_project writes valid project.toml
- scaffold_project writes valid start.ron
- scaffold_project errors on existing directory

`virelai_project` (recent_projects):
- Load from empty file → empty list
- Add project → appears in list
- Add same project twice → moves to top, no duplicate
- Cap at 20 entries
- Remove project
- Save and reload round-trip

**Integration (manual testing):**
- `virelai new my-game` creates correct directory structure
- `virelai new my-game` then `cargo run -- run --project my-game/project.toml` → game starts with starter room
- Editor opens without --project → Welcome screen shows
- Editor with --project → skips welcome, loads project
- Create new project from welcome screen → editor transitions to project mode
- Click recent project → loads correctly
- Missing project shows grayed in recent list
- Asset browser shows folder tree, click to navigate
- Drag PNG from Explorer → copied to art/ folder
- Drag asset from browser to inspector field → field updated
- Right-click folder → create subfolder
- Project menu → switch between projects
- Switch project with unsaved changes → save prompt
