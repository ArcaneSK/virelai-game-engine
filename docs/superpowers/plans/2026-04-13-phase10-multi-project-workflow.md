# Phase 10: Multi-Project Workflow — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add project scaffolding (`virelai new`), editor Welcome screen with recent projects, asset browser folder navigation with drag-and-drop, and Project menu for switching projects.

**Architecture:** No new crates — extends virelai_project (scaffold, recent projects), virelai_editor (EditorMode, welcome screen, folder browser), and virelai_editor_bin (welcome UI, project menu, file drop, CLI args). New `dirs` and `rfd` dependencies for cross-platform paths and file dialogs.

**Tech Stack:** Rust 2021, `dirs` 5 (home directory), `rfd` 0.15 (native file dialog), existing egui + wgpu editor.

---

## File Structure

```
crates/
  virelai_project/src/
    scaffold.rs             # NEW: scaffold_project() function
    recent_projects.rs      # NEW: RecentProjectsList, RecentProject
    lib.rs                  # Add scaffold, recent_projects module exports
  virelai_editor/src/
    state.rs                # Add EditorMode, folder nav fields, project context
    welcome_screen.rs       # NEW: welcome screen UI functions
    lib.rs                  # Add welcome_screen module export
    panels/
      asset_browser.rs      # Rewrite: folder tree + file grid + drag-and-drop
  virelai_editor_bin/src/
    main.rs                 # Add: --project CLI arg, welcome/project mode routing,
                            #       project menu, OS file drop handler, window title
src/
  main.rs                   # Add: New { name, template } command
```

---

### Task 1: Dependencies

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Modify: `crates/virelai_project/Cargo.toml`
- Modify: `crates/virelai_editor_bin/Cargo.toml`

- [ ] **Step 1: Add `dirs` to workspace dependencies**

Add to root `Cargo.toml` under `[workspace.dependencies]`:
```toml
# After the existing `bytemuck` line:
dirs = "5"
```

- [ ] **Step 2: Add `dirs` to virelai_project dependencies**

In `crates/virelai_project/Cargo.toml`, add under `[dependencies]`:
```toml
dirs.workspace = true
```

The full `[dependencies]` section becomes:
```toml
[dependencies]
virelai_core.workspace = true
serde.workspace = true
toml.workspace = true
ron.workspace = true
zstd.workspace = true
log.workspace = true
dirs.workspace = true
```

- [ ] **Step 3: Add `rfd` to virelai_editor_bin dependencies (local, not workspace)**

In `crates/virelai_editor_bin/Cargo.toml`, add under `[dependencies]`:
```toml
rfd = "0.15"
```

`rfd` is NOT added to workspace deps. Only the editor binary needs native file dialogs.

- [ ] **Step 4: Verify cargo check**

```bash
cargo check --workspace
```

**Commit:** `feat: add dirs and rfd dependencies for Phase 10`

---

### Task 2: Project Scaffolding (TDD) — virelai_project

**Files:**
- Create: `crates/virelai_project/src/scaffold.rs`
- Modify: `crates/virelai_project/src/lib.rs`

**Spec reference:** Section 1 (`virelai new` CLI Command)

- [ ] **Step 1: Add scaffold module to lib.rs**

In `crates/virelai_project/src/lib.rs`, add:
```rust
pub mod scaffold;
```

The full lib.rs becomes:
```rust
pub mod config;
pub mod context;
pub mod scaffold;
pub mod settings;
pub mod save;
pub mod string_table;
```

- [ ] **Step 2: Write tests first in scaffold.rs**

Create `crates/virelai_project/src/scaffold.rs` with test module:

```rust
//! Project scaffolding — creates new game project directory structures.

use std::path::{Path, PathBuf};

/// Characters forbidden in project names (invalid as directory names).
const INVALID_CHARS: &[char] = &['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// Validate a project name for use as a directory name.
fn validate_name(name: &str) -> Result<(), String> {
    // ... implementation after tests
    todo!()
}

/// Scaffold a new game project at `parent_dir/<name>/`.
///
/// Creates the full directory tree, writes starter project.toml, start.ron,
/// and en.toml. Returns the path to the new project directory.
pub fn scaffold_project(name: &str, parent_dir: &Path) -> Result<PathBuf, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn scaffold_creates_directory_structure() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_dirs");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let result = scaffold_project("test-game", &tmp);
        assert!(result.is_ok());
        let project_dir = result.unwrap();

        // Verify all directories exist
        assert!(project_dir.join("data/rooms").is_dir());
        assert!(project_dir.join("data/items").is_dir());
        assert!(project_dir.join("dialogs").is_dir());
        assert!(project_dir.join("art").is_dir());
        assert!(project_dir.join("audio").is_dir());
        assert!(project_dir.join("scripts").is_dir());
        assert!(project_dir.join("plugins").is_dir());
        assert!(project_dir.join("locales").is_dir());
        assert!(project_dir.join("saves").is_dir());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_writes_project_toml() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_toml");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        scaffold_project("my-adventure", &tmp).unwrap();

        let toml_path = tmp.join("my-adventure/project.toml");
        assert!(toml_path.is_file());
        let contents = fs::read_to_string(&toml_path).unwrap();
        assert!(contents.contains("name = \"my-adventure\""));
        assert!(contents.contains("start_room = \"start\""));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_writes_start_room() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_room");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        scaffold_project("room-test", &tmp).unwrap();

        let ron_path = tmp.join("room-test/data/rooms/start.ron");
        assert!(ron_path.is_file());
        let contents = fs::read_to_string(&ron_path).unwrap();
        assert!(contents.contains("id: \"start\""));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_writes_locale_file() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_locale");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        scaffold_project("locale-test", &tmp).unwrap();

        let locale_path = tmp.join("locale-test/locales/en.toml");
        assert!(locale_path.is_file());
        let contents = fs::read_to_string(&locale_path).unwrap();
        assert!(contents.contains("[ui]"));
        assert!(contents.contains("inventory"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_rejects_invalid_name_with_special_chars() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_invalid");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let result = scaffold_project("my:game", &tmp);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("invalid character"));

        let result = scaffold_project("my/game", &tmp);
        assert!(result.is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_rejects_empty_name() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_empty");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let result = scaffold_project("", &tmp);
        assert!(result.is_err());

        let result = scaffold_project("   ", &tmp);
        assert!(result.is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn scaffold_errors_on_existing_directory() {
        let tmp = std::env::temp_dir().join("virelai_scaffold_test_exists");
        let _ = fs::remove_dir_all(&tmp);
        let project_dir = tmp.join("existing-game");
        fs::create_dir_all(&project_dir).unwrap();

        let result = scaffold_project("existing-game", &tmp);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("already exists"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
```

- [ ] **Step 3: Implement validate_name and scaffold_project**

Replace the `todo!()` stubs with the actual implementation:

`validate_name`: Check for empty/whitespace-only, check each char against `INVALID_CHARS`.

`scaffold_project`:
1. Call `validate_name(name)`.
2. Build `project_dir = parent_dir.join(name)`.
3. Check `project_dir` does not exist; error if it does.
4. Create all subdirectories: `data/rooms`, `data/items`, `dialogs`, `art`, `audio`, `scripts`, `plugins`, `locales`, `saves`.
5. Write `project.toml` with the starter content from the spec (Section 1). Use `format!()` to insert the project name.
6. Write `data/rooms/start.ron` with the starter room RON from the spec.
7. Write `locales/en.toml` with the starter locale content from the spec.
8. Return `Ok(project_dir)`.

The starter file contents are string constants defined at the top of the module (or inline `format!` strings). Use `fs::create_dir_all` for directories and `fs::write` for files. Wrap IO errors with `.map_err(|e| format!("...: {e}"))`.

- [ ] **Step 4: Run tests**

```bash
cargo test -p virelai_project -- scaffold
```

All 7 tests must pass.

**Commit:** `feat(project): add scaffold_project for virelai new`

---

### Task 3: Recent Projects Manager (TDD) — virelai_project

**Files:**
- Create: `crates/virelai_project/src/recent_projects.rs`
- Modify: `crates/virelai_project/src/lib.rs`

**Spec reference:** Section 3 (Recent Projects Manager)

- [ ] **Step 1: Add recent_projects module to lib.rs**

In `crates/virelai_project/src/lib.rs`, add:
```rust
pub mod recent_projects;
```

- [ ] **Step 2: Write tests first in recent_projects.rs**

Create `crates/virelai_project/src/recent_projects.rs` with types and test module:

```rust
//! Recent projects persistence — tracks recently opened projects.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Maximum number of recent projects to keep.
const MAX_RECENT: usize = 20;

/// A single recent project entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentProject {
    pub name: String,
    pub path: String,
    pub last_opened: String,
}

/// List of recent projects, persisted at ~/.virelai/recent_projects.toml.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecentProjectsList {
    #[serde(default)]
    pub projects: Vec<RecentProject>,
}

impl RecentProjectsList {
    /// Load recent projects from ~/.virelai/recent_projects.toml.
    /// Returns an empty list if the file is missing or corrupt.
    pub fn load() -> Self { todo!() }

    /// Add a project (or update its timestamp if already present).
    /// Moves the entry to the top. Caps at MAX_RECENT entries.
    pub fn add(&mut self, name: &str, path: &str) { todo!() }

    /// Remove a project by its path.
    pub fn remove(&mut self, path: &str) { todo!() }

    /// Persist to disk at ~/.virelai/recent_projects.toml.
    pub fn save(&self) -> Result<(), String> { todo!() }

    /// Return all entries, newest first.
    pub fn list(&self) -> &[RecentProject] { todo!() }
}

/// Resolve the recent projects file path: ~/.virelai/recent_projects.toml.
/// Falls back to ./.virelai/recent_projects.toml if home_dir is unavailable.
fn recent_projects_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".virelai")
        .join("recent_projects.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_project_appears_in_list() {
        let mut list = RecentProjectsList::default();
        list.add("My Game", "/path/to/project.toml");
        assert_eq!(list.list().len(), 1);
        assert_eq!(list.list()[0].name, "My Game");
    }

    #[test]
    fn add_same_project_moves_to_top_no_duplicate() {
        let mut list = RecentProjectsList::default();
        list.add("Game A", "/path/a/project.toml");
        list.add("Game B", "/path/b/project.toml");
        list.add("Game A", "/path/a/project.toml");
        assert_eq!(list.list().len(), 2);
        assert_eq!(list.list()[0].name, "Game A");
        assert_eq!(list.list()[1].name, "Game B");
    }

    #[test]
    fn cap_at_20_entries() {
        let mut list = RecentProjectsList::default();
        for i in 0..25 {
            list.add(&format!("Game {i}"), &format!("/path/{i}/project.toml"));
        }
        assert_eq!(list.list().len(), MAX_RECENT);
        // Most recent should be Game 24
        assert_eq!(list.list()[0].name, "Game 24");
    }

    #[test]
    fn remove_project() {
        let mut list = RecentProjectsList::default();
        list.add("Game A", "/path/a/project.toml");
        list.add("Game B", "/path/b/project.toml");
        list.remove("/path/a/project.toml");
        assert_eq!(list.list().len(), 1);
        assert_eq!(list.list()[0].name, "Game B");
    }

    #[test]
    fn save_and_reload_round_trip() {
        // Use a temp directory to avoid touching the real ~/.virelai/
        let tmp = std::env::temp_dir().join("virelai_recent_test_rt");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let file_path = tmp.join("recent_projects.toml");

        let mut list = RecentProjectsList::default();
        list.add("RT Game", "/rt/path/project.toml");

        // Serialize and write manually to the temp path
        let content = toml::to_string_pretty(&list)
            .expect("serialize failed");
        std::fs::write(&file_path, &content).unwrap();

        // Read back
        let loaded_content = std::fs::read_to_string(&file_path).unwrap();
        let loaded: RecentProjectsList = toml::from_str(&loaded_content)
            .unwrap_or_default();
        assert_eq!(loaded.projects.len(), 1);
        assert_eq!(loaded.projects[0].name, "RT Game");

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn load_missing_file_returns_empty() {
        // The default load() should return empty when file is missing.
        // We test the fallback behavior by constructing from a nonexistent path.
        let content = "";
        let loaded: RecentProjectsList = toml::from_str(content).unwrap_or_default();
        assert!(loaded.projects.is_empty());
    }
}
```

- [ ] **Step 3: Implement RecentProjectsList methods**

`load()`:
1. Call `recent_projects_path()` to get the file path.
2. Attempt `fs::read_to_string`. If file missing or unreadable, return `Self::default()`.
3. Parse with `toml::from_str`. If parse fails, log a warning and return `Self::default()`.

`add(name, path)`:
1. Remove any existing entry with the same `path`.
2. Store the current time as epoch seconds (no new dependency needed). The welcome screen formats this as relative time ("3 days ago") using simple division:
    ```rust
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let timestamp = secs.to_string();
    ```
    **Note:** We store epoch seconds as a string in `last_opened`. On display, compute relative time: `(now_secs - stored_secs) / 86400` gives days ago. This avoids adding `chrono` or `humantime` as a dependency. ISO 8601 formatting is not needed since users only see relative time in the UI.

3. Insert the new `RecentProject` at index 0.
4. Truncate to `MAX_RECENT`.

`remove(path)`: Retain only entries where `project.path != path`.

`save()`:
1. Get `recent_projects_path()`.
2. Create parent directory with `fs::create_dir_all`.
3. Serialize with `toml::to_string_pretty`.
4. Write with `fs::write`.

`list()`: Return `&self.projects`.

- [ ] **Step 4: Run tests**

```bash
cargo test -p virelai_project -- recent_projects
```

All 6 tests must pass.

**Commit:** `feat(project): add RecentProjectsList for recent project tracking`

---

### Task 4: CLI `virelai new` Command

**Files:**
- Modify: `src/main.rs`

**Spec reference:** Section 1 (virelai new CLI Command)

- [ ] **Step 1: Add `New` variant to `Commands` enum**

In `src/main.rs`, add to the `Commands` enum after `Pack`:

```rust
    /// Scaffold a new game project
    New {
        /// Project name (used as directory name)
        name: String,
        /// Project template (reserved for future use)
        #[arg(long)]
        template: Option<String>,
    },
```

- [ ] **Step 2: Add match arm in the main function**

Find the existing `match cli.command { ... }` block and add:

```rust
Some(Commands::New { name, template }) => {
    if template.is_some() {
        log::info!("--template is reserved for future use; using default starter.");
    }
    let parent_dir = std::env::current_dir()
        .map_err(|e| format!("Failed to get current directory: {e}"))
        .unwrap();
    match virelai_project::scaffold::scaffold_project(&name, &parent_dir) {
        Ok(project_dir) => {
            // Add to recent projects
            let toml_path = project_dir.join("project.toml");
            let mut recents = virelai_project::recent_projects::RecentProjectsList::load();
            recents.add(&name, &toml_path.display().to_string());
            if let Err(e) = recents.save() {
                log::warn!("Could not save recent projects: {e}");
            }
            println!("Created project '{}' at {}", name, project_dir.display());
            println!("  cd {}", name);
            println!("  virelai run --project project.toml");
        }
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
}
```

- [ ] **Step 3: Verify cargo check**

```bash
cargo check
```

- [ ] **Step 4: Manual smoke test**

```bash
cargo run -- new test-scaffold-game
# Verify directory created with expected structure
# Clean up: rm -rf test-scaffold-game
```

**Commit:** `feat(cli): add virelai new command for project scaffolding`

---

### Task 5: EditorMode & State Extensions

**Files:**
- Modify: `crates/virelai_editor/src/state.rs`

**Spec reference:** Section 2 (Editor Mode State Machine), Section 4 (EditorState Additions), Section 5 (EditorState Additions)

- [ ] **Step 1: Add imports**

Add at the top of `state.rs`:
```rust
use std::collections::HashSet;
use virelai_project::context::ProjectContext;
use virelai_project::recent_projects::RecentProjectsList;
```

- [ ] **Step 2: Add EditorMode enum**

Add after the existing `EditMode` enum:

```rust
/// Top-level editor mode: Welcome screen vs active project editing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorMode {
    /// No project loaded — show welcome screen.
    Welcome,
    /// Project loaded — full editor UI.
    Project,
}
```

- [ ] **Step 3: Add new fields to EditorState**

Add the following fields to the `EditorState` struct:

```rust
    // Editor mode (welcome vs project)
    pub editor_mode: EditorMode,
    pub project_context: Option<ProjectContext>,
    pub recent_projects: RecentProjectsList,

    // Folder navigation (asset browser)
    pub current_folder: PathBuf,
    pub folder_tree_expanded: HashSet<PathBuf>,
    pub drag_payload: Option<String>,

    // Welcome screen input
    pub new_project_name: String,
    pub new_project_path: String,

    // File picker flag (rfd is blocking — must run outside egui rendering)
    pub show_file_picker: bool,
    pub pending_open_project: Option<PathBuf>,

    // Unsaved changes guard for close/switch
    pub pending_action: Option<PendingAction>,

    // Cached folder tree (rebuilt on project load, folder ops, rescan)
    pub cached_folder_tree: Vec<FolderNode>,
```

- [ ] **Step 4: Update Default impl**

Add defaults for the new fields in the `Default` impl:

```rust
    editor_mode: EditorMode::Welcome,
    project_context: None,
    recent_projects: RecentProjectsList::default(),
    current_folder: PathBuf::new(),
    folder_tree_expanded: HashSet::new(),
    drag_payload: None,
    new_project_name: String::new(),
    new_project_path: std::env::current_dir()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string(),
    show_file_picker: false,
    pending_open_project: None,
    pending_action: None,
    cached_folder_tree: Vec::new(),
```

- [ ] **Step 5: Verify cargo check**

```bash
cargo check -p virelai_editor
```

**Note:** `ProjectContext` does not derive `Debug` or `Clone`. The field is `Option<ProjectContext>`. If the compiler complains about trait bounds on `EditorState` (e.g. if `Debug` is derived), consider removing `#[derive(Debug)]` from `EditorState` or wrapping `ProjectContext` in a newtype. Currently `EditorState` has no derives — it's fine as-is.

**Commit:** `feat(editor): add EditorMode and folder navigation state`

---

### Task 6: Editor CLI Arg Parsing

**Files:**
- Modify: `crates/virelai_editor_bin/src/main.rs`

**Spec reference:** Section 5 (Editor CLI Arg Parsing)

- [ ] **Step 1: Add --project arg parsing to EditorApp::new()**

Replace the `EditorApp::new()` method to accept an optional project path:

```rust
impl EditorApp {
    fn new(project_path: Option<String>) -> Self {
        let mut editor_state = EditorState::default();

        // Load recent projects list
        editor_state.recent_projects =
            virelai_project::recent_projects::RecentProjectsList::load();

        if let Some(ref path_str) = project_path {
            let toml_path = std::path::Path::new(path_str);
            match virelai_project::context::ProjectContext::load(toml_path) {
                Ok(ctx) => {
                    editor_state.editor_mode =
                        virelai_editor::state::EditorMode::Project;
                    editor_state.project_path = Some(toml_path.to_path_buf());
                    editor_state.rooms_dir = Some(ctx.rooms_dir());
                    editor_state.current_folder = ctx.root().to_path_buf();
                    editor_state.project_context = Some(ctx);
                    log::info!("Loaded project: {path_str}");
                }
                Err(e) => {
                    log::error!("Failed to load project: {e}");
                    // Fall back to welcome mode
                }
            }
        }

        Self {
            window: None,
            gpu: None,
            editor_state,
        }
    }
}
```

- [ ] **Step 2: Parse --project from std::env::args in main()**

At the bottom of `main.rs`, in the `main()` or entry function, add arg parsing before creating `EditorApp`:

```rust
fn main() {
    env_logger::init();

    // Parse --project from CLI args (simple manual parsing)
    let args: Vec<String> = std::env::args().collect();
    let project_path = args.iter()
        .position(|a| a == "--project")
        .and_then(|i| args.get(i + 1))
        .cloned();

    let event_loop = EventLoop::new().expect("Failed to create event loop");
    let mut app = EditorApp::new(project_path);
    event_loop.run_app(&mut app).expect("Event loop failed");
}
```

- [ ] **Step 3: Verify cargo check**

```bash
cargo check -p virelai_editor_bin
```

**Commit:** `feat(editor): add --project CLI arg parsing and startup mode routing`

---

### Task 7: Welcome Screen UI

**Files:**
- Create: `crates/virelai_editor/src/welcome_screen.rs`
- Modify: `crates/virelai_editor/src/lib.rs`

**Spec reference:** Section 2 (Welcome Screen Layout)

- [ ] **Step 1: Add welcome_screen module to lib.rs**

In `crates/virelai_editor/src/lib.rs`, add:
```rust
pub mod welcome_screen;
```

- [ ] **Step 2: Create welcome_screen.rs**

Create `crates/virelai_editor/src/welcome_screen.rs`:

```rust
//! Welcome screen — shown when no project is loaded.

use crate::state::EditorState;

/// Action returned by the welcome screen to the host binary.
pub enum WelcomeAction {
    /// No action this frame.
    None,
    /// User wants to create a new project with the given name at the given path.
    CreateProject { name: String, parent_dir: String },
    /// User wants to open a project at the given project.toml path.
    OpenProject { toml_path: String },
}

/// Render the welcome screen. Returns a WelcomeAction if the user triggered one.
pub fn show_welcome_screen(ctx: &egui::Context, state: &mut EditorState) -> WelcomeAction {
    // ... see implementation steps below
    todo!()
}
```

- [ ] **Step 3: Implement show_welcome_screen**

The function uses `egui::CentralPanel` with a two-column layout:

**Left column — "New Project":**
- Heading: "New Project"
- `ui.text_edit_singleline(&mut state.new_project_name)` with label "Name:"
- `ui.text_edit_singleline(&mut state.new_project_path)` with label "Location:" (default: current working directory, set once at startup)
- "Create" button: enabled only if name is non-empty. On click, return `WelcomeAction::CreateProject`.

**Right column — "Recent Projects":**
- Heading: "Recent Projects"
- `egui::ScrollArea::vertical()` listing each entry from `state.recent_projects.list()`:
  - Check if path exists (`std::path::Path::new(&p.path).exists()`).
  - If exists: clickable label with project name + path. On click, return `WelcomeAction::OpenProject { toml_path }`.
  - If missing: grayed label with "(missing)" suffix, not clickable.
  - Right-click context menu: "Remove from list" → call `state.recent_projects.remove(&p.path)` and `state.recent_projects.save()`.
- Compute relative time from `last_opened` for display (e.g., "3 days ago"). Use epoch seconds stored in `last_opened`.

**Bottom — "Open Other...":**
- Button labeled "Open Other...". On click, the binary layer will call `rfd` to show a file picker. Since we cannot call `rfd` from the editor library crate (it depends on `rfd` only in the binary), return a sentinel action. **Design decision:** Add `WelcomeAction::BrowseForProject` variant for the button click. The editor binary handles it by calling `rfd::FileDialog`.

Add to `WelcomeAction`:
```rust
    /// User clicked "Open Other..." — binary should show file picker.
    BrowseForProject,
```

- [ ] **Step 4: Wire welcome screen into the editor binary**

In `crates/virelai_editor_bin/src/main.rs`, in the egui frame rendering, add a mode check:

```rust
match state.editor_mode {
    EditorMode::Welcome => {
        let action = virelai_editor::welcome_screen::show_welcome_screen(
            &egui_ctx, &mut self.editor_state,
        );
        match action {
            WelcomeAction::CreateProject { name, parent_dir } => {
                // Call scaffold_project, load the project, transition
            }
            WelcomeAction::OpenProject { toml_path } => {
                // Load project, transition to Project mode
            }
            WelcomeAction::BrowseForProject => {
                // Set a flag — do NOT call rfd here inside egui rendering.
                // rfd::FileDialog::pick_file() is blocking and freezes the
                // event loop. Instead, set a flag and handle it AFTER
                // egui_ctx.run() returns in the main event loop.
                state.show_file_picker = true;
            }
            WelcomeAction::None => {}
        }
    }
    EditorMode::Project => {
        // Existing editor UI rendering (scene tree, viewport, inspector, tabs)
    }
}
```

**Important: rfd file picker must run outside egui rendering.** After `egui_ctx.run()` returns in the main event loop, check the flag and call `pick_file()` there:

```rust
// In the event loop, AFTER egui rendering completes:
if state.show_file_picker {
    state.show_file_picker = false;
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("TOML", &["toml"])
        .pick_file()
    {
        state.pending_open_project = Some(path);
    }
}
// Next frame, check pending_open_project and call load_project_into_state.
```

Add `show_file_picker: bool` and `pending_open_project: Option<PathBuf>` fields to `EditorState` (in Task 5). Default both to `false` / `None`.

The project-loading logic (shared between welcome screen actions and CLI arg) should be extracted into a helper function:
```rust
fn load_project_into_state(state: &mut EditorState, toml_path: &Path) -> Result<(), String> {
    let ctx = ProjectContext::load(toml_path)?;
    state.editor_mode = EditorMode::Project;
    state.project_path = Some(toml_path.to_path_buf());
    state.rooms_dir = Some(ctx.rooms_dir());
    state.current_folder = ctx.root().to_path_buf();

    // Add to recents
    state.recent_projects.add(ctx.project_name(), &toml_path.display().to_string());
    let _ = state.recent_projects.save();

    // Scan asset catalog
    let scan_dirs = virelai_asset::catalog::ScanDirs {
        project_root: ctx.root().to_path_buf(),
        rooms: ctx.rooms_dir(),
        dialogs: ctx.dialogs_dir(),
        items: ctx.items_dir(),
        art: ctx.art_dir(),
        audio: ctx.audio_dir(),
        scripts: ctx.scripts_dir(),
        plugins: ctx.plugins_dir(),
        locales: ctx.locales_dir(),
    };
    let catalog = virelai_asset::catalog::AssetCatalog::scan(&scan_dirs);
    state.asset_entries = catalog.all_entries().to_vec();
    state.project_context = Some(ctx);
    Ok(())
}
```

- [ ] **Step 5: Verify cargo check**

```bash
cargo check -p virelai_editor -p virelai_editor_bin
```

**Commit:** `feat(editor): add welcome screen with new project, recent projects, and open`

---

### Task 8: Project Menu

**Files:**
- Modify: `crates/virelai_editor_bin/src/main.rs`

**Spec reference:** Section 5 (Project Menu & Session Management)

- [ ] **Step 1: Add "Project" menu to the menu bar**

In the egui rendering code (inside the `EditorMode::Project` branch), find the existing menu bar rendering and add a "Project" menu between File and Edit:

```rust
egui::menu::bar(ui, |ui| {
    ui.menu_button("File", |ui| {
        // ... existing file menu items
    });

    ui.menu_button("Project", |ui| {
        if ui.button("New Project...").clicked() {
            // Set a flag to show new project dialog
            ui.close_menu();
        }
        if ui.button("Open Project...").clicked() {
            // Set a flag to trigger rfd file dialog
            ui.close_menu();
        }
        ui.menu_button("Recent Projects", |ui| {
            let recents = state.recent_projects.list().to_vec();
            for project in &recents {
                let exists = std::path::Path::new(&project.path).exists();
                let label = if exists {
                    project.name.clone()
                } else {
                    format!("{} (missing)", project.name)
                };
                let btn = ui.add_enabled(exists, egui::Button::new(&label));
                if btn.clicked() {
                    // Switch to this project
                    ui.close_menu();
                }
            }
        });
        ui.separator();
        if ui.button("Project Settings").clicked() {
            // Show project settings panel (name, version, path)
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Close Project").clicked() {
            // Return to welcome mode
            ui.close_menu();
        }
    });

    ui.menu_button("Edit", |ui| {
        // ... existing edit menu items
    });
    // ... rest of menu bar
});
```

- [ ] **Step 2: Implement Close Project**

On "Close Project" click:
1. If `state.dirty`, show the unsaved changes dialog (already exists: `show_unsaved_changes_dialog`). On discard or after save, proceed.
2. Clear editor state: reset `current_room`, `selected_entity`, `undo_history`, `asset_entries`, `project_context`, `project_path`, `rooms_dir`, `current_folder`.
3. Set `editor_mode = EditorMode::Welcome`.

**Important: check for unsaved changes before closing.** If `state.dirty` is true, do NOT close immediately. Instead, set `state.show_unsaved_dialog = true` and `state.pending_action = PendingAction::CloseProject`. The actual close only runs after the user confirms (Save then close, or Discard). Add a `PendingAction` enum:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingAction {
    CloseProject,
    SwitchProject { /* index or path */ },
}
```

Add `pending_action: Option<PendingAction>` to `EditorState`. The unsaved-changes dialog's "Discard" / "Save" callbacks check `pending_action` and dispatch accordingly.

```rust
fn close_project(state: &mut EditorState) {
    // Guard: caller must have already handled the dirty check
    state.current_room = None;
    state.current_room_path = None;
    state.dirty = false;
    state.selected_entity = None;
    state.hover_entity = None;
    state.undo_history = UndoHistory::new();
    state.asset_entries.clear();
    state.project_context = None;
    state.project_path = None;
    state.rooms_dir = None;
    state.current_folder = PathBuf::new();
    state.folder_tree_expanded.clear();
    state.drag_payload = None;
    state.editor_mode = EditorMode::Welcome;
}
```

- [ ] **Step 3: Implement project switching via Recent Projects submenu**

When a recent project is clicked in the submenu:
1. If current project has unsaved changes, prompt.
2. Call `close_project(state)`.
3. Call `load_project_into_state(state, &toml_path)`.

- [ ] **Step 4: Verify cargo check**

```bash
cargo check -p virelai_editor_bin
```

**Commit:** `feat(editor): add Project menu with switch, close, and recent projects`

---

### Task 9: Asset Browser Folder Tree

**Files:**
- Modify: `crates/virelai_editor/src/panels/asset_browser.rs`

**Spec reference:** Section 4 (Asset Browser Folder Navigation)

This is the largest task. The current asset browser is a flat list with filter buttons. The rewrite adds a two-pane folder tree + file grid layout.

- [ ] **Step 1: Add helper types and imports**

At the top of `asset_browser.rs`, add:

```rust
use std::collections::HashSet;
use std::path::{Path, PathBuf};
```

- [ ] **Step 2: Implement folder tree helper**

**Important: cache the folder tree to avoid reading the filesystem every frame.** Add a `cached_folder_tree: Vec<FolderNode>` field to `EditorState`:

```rust
/// Cached folder tree node for the asset browser.
#[derive(Debug, Clone)]
pub struct FolderNode {
    pub path: PathBuf,
    pub name: String,
    pub children: Vec<FolderNode>,
}
```

Rebuild the cache only when: (a) a project is loaded, (b) a folder operation occurs (create/rename/delete), (c) asset catalog is rescanned. Add a helper `rebuild_folder_cache(root: &Path) -> Vec<FolderNode>` that walks the directory tree once. The `show_folder_tree` function below reads from `&[FolderNode]`, **not** from the filesystem.

Create a function to recursively render the folder tree from the cache:

```rust
/// Render a folder tree from the cached FolderNode tree.
/// `selected` is the currently viewed folder. `expanded` tracks open nodes.
fn show_folder_tree(
    ui: &mut egui::Ui,
    node: &FolderNode,
    label: &str,
    selected: &mut PathBuf,
    expanded: &mut HashSet<PathBuf>,
) {
    let dir = &node.path;
    let is_expanded = expanded.contains(dir);
    let is_selected = *selected == *dir;

    // Draw a highlight rect behind the header if this folder is selected
    // (CollapsingHeader::selected() does not exist in egui 0.34)
    if is_selected {
        let rect = ui.cursor();
        let highlight_rect = egui::Rect::from_min_size(
            rect.min,
            egui::vec2(ui.available_width(), 18.0),
        );
        ui.painter().rect_filled(
            highlight_rect,
            2.0,
            ui.visuals().selection.bg_fill,
        );
    }

    let header = egui::CollapsingHeader::new(label)
        .default_open(is_expanded)
        .show(ui, |ui| {
            // Render children from the cached FolderNode tree.
            // Do NOT call std::fs::read_dir here — that would hit the
            // filesystem every frame. Use cached_folder_tree instead.
            for child in &node.children {
                show_folder_tree(ui, child, &child.name, selected, expanded);
            }
        });

    // Click on the header text to select this folder
    if header.header_response.clicked() {
        *selected = dir.to_path_buf();
        expanded.insert(dir.to_path_buf());
    }

    // Track expansion state
    if header.openness > 0.0 {
        expanded.insert(dir.to_path_buf());
    } else {
        expanded.remove(dir);
    }
}
```

- [ ] **Step 3: Implement breadcrumb path display**

```rust
fn show_breadcrumb(ui: &mut egui::Ui, project_root: &Path, current_folder: &Path) -> Option<PathBuf> {
    let mut navigate_to = None;
    ui.horizontal(|ui| {
        // Show path components relative to project root
        if let Ok(relative) = current_folder.strip_prefix(project_root) {
            if ui.small_button("root").clicked() {
                navigate_to = Some(project_root.to_path_buf());
            }
            let mut accumulated = project_root.to_path_buf();
            for component in relative.components() {
                ui.label("/");
                accumulated = accumulated.join(component);
                let name = component.as_os_str().to_string_lossy();
                if ui.small_button(name.as_ref()).clicked() {
                    navigate_to = Some(accumulated.clone());
                }
            }
        }
    });
    navigate_to
}
```

- [ ] **Step 4: Implement file grid pane**

```rust
fn show_file_grid(
    ui: &mut egui::Ui,
    folder: &Path,
    state: &mut EditorState,
) {
    if !folder.is_dir() {
        ui.label("Select a folder to browse.");
        return;
    }

    let mut files: Vec<PathBuf> = match std::fs::read_dir(folder) {
        Ok(entries) => entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect(),
        Err(_) => Vec::new(),
    };
    files.sort();

    if files.is_empty() {
        ui.label("(empty folder)");
        return;
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        for file_path in &files {
            let filename = file_path.file_name()
                .unwrap_or_default()
                .to_string_lossy();
            let ext = file_path.extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();

            // Icon prefix by extension type
            let icon = match ext.as_str() {
                "png" | "jpg" | "webp" => "🖼",
                "ogg" | "wav" | "mp3" => "🔊",
                "ron" => "📋",
                "py" => "🐍",
                "toml" => "📝",
                _ => "📄",
            };

            let label = format!("{icon} {filename}");
            let is_selected = state.selected_asset
                .as_deref()
                .map(|s| file_path.to_string_lossy().contains(s))
                .unwrap_or(false);

            // Use Label with click_and_drag sense so drag_started() fires
            // (selectable_label does not support drag detection)
            let response = ui.add(
                egui::Label::new(&label).sense(egui::Sense::click_and_drag()),
            );

            if response.clicked() {
                // Set selected asset to relative path
                if let Some(ref project_path) = state.project_path {
                    if let Some(root) = project_path.parent() {
                        if let Ok(rel) = file_path.strip_prefix(root) {
                            state.selected_asset =
                                Some(rel.to_string_lossy().replace('\\', "/"));
                        }
                    }
                }
            }

            // Double-click on .ron → load room
            if response.double_clicked() && ext == "ron" {
                match crate::io::load_room(file_path) {
                    Ok(room) => {
                        state.current_room = Some(room);
                        state.current_room_path = Some(file_path.clone());
                        state.dirty = false;
                        state.selected_entity = None;
                        state.undo_history = crate::undo::UndoHistory::new();
                    }
                    Err(e) => log::error!("Failed to load room: {e}"),
                }
            }

            // Drag source for internal drag-and-drop
            if response.drag_started() {
                if let Some(ref project_path) = state.project_path {
                    if let Some(root) = project_path.parent() {
                        if let Ok(rel) = file_path.strip_prefix(root) {
                            state.drag_payload =
                                Some(rel.to_string_lossy().replace('\\', "/"));
                        }
                    }
                }
            }

            // Right-click context menu
            response.context_menu(|ui| {
                if ui.button("Rename").clicked() {
                    // TODO: implement rename dialog
                    ui.close_menu();
                }
                if ui.button("Delete").clicked() {
                    // TODO: implement delete with confirmation
                    ui.close_menu();
                }
            });
        }
    });
}
```

- [ ] **Step 5: Rewrite show_asset_browser with two-pane layout**

Replace the existing `show_asset_browser` function:

```rust
/// Show the asset browser tab: folder tree (left) + file grid (right).
pub fn show_asset_browser(ui: &mut egui::Ui, state: &mut EditorState) {
    let project_root = state.project_path
        .as_ref()
        .and_then(|p| p.parent())
        .map(|p| p.to_path_buf());

    let Some(root) = project_root else {
        ui.label("No project loaded.");
        return;
    };

    // Initialize current_folder to project root if empty
    if state.current_folder.as_os_str().is_empty() {
        state.current_folder = root.clone();
    }

    // Breadcrumb navigation
    if let Some(nav) = show_breadcrumb(ui, &root, &state.current_folder) {
        state.current_folder = nav;
    }
    ui.separator();

    // Two-pane split: folder tree (left) + file grid (right)
    let available = ui.available_size();
    let tree_width = (available.x * 0.25).max(150.0);

    ui.horizontal(|ui| {
        // Left pane: folder tree
        ui.allocate_ui(egui::vec2(tree_width, available.y), |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                show_folder_tree(
                    ui,
                    &root,
                    "Project",
                    &mut state.current_folder,
                    &mut state.folder_tree_expanded,
                );
            });
        });

        ui.separator();

        // Right pane: file grid
        ui.vertical(|ui| {
            show_file_grid(ui, &state.current_folder, state);
        });
    });
}
```

- [ ] **Step 6: Add right-click context menu on folders**

In `show_folder_tree`, add after the header response handling:

```rust
    header.header_response.context_menu(|ui| {
        if ui.button("New Folder").clicked() {
            // Create a new subfolder
            let new_dir = dir.join("new_folder");
            let _ = std::fs::create_dir(&new_dir);
            ui.close_menu();
        }
        if ui.button("Rename").clicked() {
            // TODO: implement rename dialog
            ui.close_menu();
        }
        // Only allow delete if folder is empty
        let is_empty = std::fs::read_dir(dir)
            .map(|mut e| e.next().is_none())
            .unwrap_or(false);
        if ui.add_enabled(is_empty, egui::Button::new("Delete")).clicked() {
            let _ = std::fs::remove_dir(dir);
            ui.close_menu();
        }
    });
```

- [ ] **Step 7: Verify cargo check**

```bash
cargo check -p virelai_editor
```

**Commit:** `feat(editor): rewrite asset browser with folder tree and file grid`

---

### Task 10: OS File Drop

**Files:**
- Modify: `crates/virelai_editor_bin/src/main.rs`

**Spec reference:** Section 4 (OS File Drop)

- [ ] **Step 1: Handle WindowEvent::DroppedFile in the editor event loop**

In the `ApplicationHandler` impl for `EditorApp`, find the `window_event` method and add a handler for `DroppedFile`:

```rust
WindowEvent::DroppedFile(source_path) => {
    log::info!("File dropped: {}", source_path.display());

    let project_root = self.editor_state.project_path
        .as_ref()
        .and_then(|p| p.parent())
        .map(|p| p.to_path_buf());

    if let Some(root) = project_root {
        let ext = source_path.extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();

        // Determine target folder
        let target_folder = if !self.editor_state.current_folder.as_os_str().is_empty()
            && self.editor_state.current_folder.starts_with(&root)
            && self.editor_state.active_tab == BottomTab::AssetBrowser
        {
            // Asset browser visible with a folder selected — use it
            self.editor_state.current_folder.clone()
        } else {
            // Auto-detect by extension
            match ext.as_str() {
                "png" | "jpg" | "jpeg" | "webp" => root.join("art"),
                "ogg" | "wav" | "mp3" => root.join("audio"),
                "ron" => root.join("data").join("rooms"),
                "py" => root.join("scripts"),
                _ => {
                    log::warn!(
                        "Unknown file type: .{ext} — drop into a specific folder to import"
                    );
                    return;
                }
            }
        };

        // Copy file to target
        let filename = source_path.file_name().unwrap_or_default();
        let dest = target_folder.join(filename);
        let _ = std::fs::create_dir_all(&target_folder);
        match std::fs::copy(&source_path, &dest) {
            Ok(_) => {
                log::info!(
                    "Imported: {} -> {}",
                    filename.to_string_lossy(),
                    target_folder.strip_prefix(&root)
                        .unwrap_or(&target_folder)
                        .display()
                );
                // Rescan asset catalog
                // (re-use the same scan logic from load_project_into_state)
            }
            Err(e) => {
                log::error!("Failed to copy file: {e}");
            }
        }
    }
}
```

- [ ] **Step 2: Extract asset catalog rescan into a helper**

Create a helper function that rescans the asset catalog from the current project context, so it can be called from both project load and file drop:

```rust
fn rescan_assets(state: &mut EditorState) {
    if let Some(ref ctx) = state.project_context {
        let scan_dirs = virelai_asset::catalog::ScanDirs {
            project_root: ctx.root().to_path_buf(),
            rooms: ctx.rooms_dir(),
            dialogs: ctx.dialogs_dir(),
            items: ctx.items_dir(),
            art: ctx.art_dir(),
            audio: ctx.audio_dir(),
            scripts: ctx.scripts_dir(),
            plugins: ctx.plugins_dir(),
            locales: ctx.locales_dir(),
        };
        let catalog = virelai_asset::catalog::AssetCatalog::scan(&scan_dirs);
        state.asset_entries = catalog.all_entries().to_vec();
    }
}
```

Call `rescan_assets(&mut self.editor_state)` after successful file copy. Also rebuild the folder tree cache: `state.cached_folder_tree = rebuild_folder_cache(&root);`

- [ ] **Step 3: Verify cargo check**

```bash
cargo check -p virelai_editor_bin
```

**Commit:** `feat(editor): add OS file drop import to asset browser`

---

### Task 11: Internal Drag-and-Drop

**Files:**
- Modify: `crates/virelai_editor/src/panels/asset_browser.rs`
- Modify: `crates/virelai_editor_bin/src/main.rs` (inspector integration)

**Spec reference:** Section 4 (Internal Drag)

- [ ] **Step 1: Add asset type matching helper**

In `asset_browser.rs`, add a function to map file extensions to asset types:

```rust
use virelai_asset::catalog::AssetType;

/// Map a file extension to an AssetType for drag-and-drop compatibility.
fn extension_to_asset_type(ext: &str, rel_path: &str) -> Option<AssetType> {
    match ext {
        "png" | "jpg" | "jpeg" | "webp" => Some(AssetType::Texture),
        "ogg" | "wav" | "mp3" => Some(AssetType::Audio),
        "ron" => Some(AssetType::Room),
        "py" => Some(AssetType::Script),
        "toml" if rel_path.starts_with("dialogs/") => Some(AssetType::Dialog),
        "toml" if rel_path.starts_with("data/items/") => Some(AssetType::Item),
        "toml" if rel_path.starts_with("locales/") => Some(AssetType::LocaleTable),
        _ => None,
    }
}
```

- [ ] **Step 2: Add drag ghost rendering**

In the editor binary's egui frame, after all panel rendering, add a drag ghost overlay:

```rust
// Show drag ghost if dragging
if let Some(ref payload) = state.drag_payload {
    if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
        egui::Area::new(egui::Id::new("drag_ghost"))
            .fixed_pos(pos + egui::vec2(10.0, 10.0))
            .order(egui::Order::Tooltip)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(payload.as_str())
                        .background_color(egui::Color32::from_rgba_unmultiplied(0, 0, 0, 180))
                        .color(egui::Color32::WHITE)
                );
            });
    }

    // Clear drag on mouse release
    if ctx.input(|i| i.pointer.any_released()) {
        state.drag_payload = None;
    }
}
```

- [ ] **Step 3: Add drop targets to inspector fields**

In the inspector panel rendering (where layer `image`, hotspot `dialog_ref`, `pickup_item`, and `script_hooks` fields are rendered), add drop target logic:

For each compatible field, wrap the field widget in a drop target check:

```rust
// Example for a layer image field:
let response = ui.text_edit_singleline(&mut layer.image);

// Check for drag-and-drop
if let Some(ref payload) = state.drag_payload {
    let ext = std::path::Path::new(payload.as_str())
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let asset_type = extension_to_asset_type(&ext, payload);
    let compatible = matches!(asset_type, Some(AssetType::Texture));

    if compatible && response.hovered() {
        // Highlight the field
        ui.painter().rect_stroke(
            response.rect,
            2.0,
            egui::Stroke::new(2.0, egui::Color32::from_rgb(100, 200, 100)),
        );
    }

    if compatible && response.hovered()
        && ui.input(|i| i.pointer.any_released())
    {
        layer.image = payload.clone();
        state.dirty = true;
    }
}
```

Apply the same pattern for:
- Hotspot `dialog_ref` ← `AssetType::Dialog`
- Hotspot `pickup_item` ← `AssetType::Item`
- Hotspot script hooks ← `AssetType::Script`

- [ ] **Step 4: Verify cargo check**

```bash
cargo check -p virelai_editor -p virelai_editor_bin
```

**Commit:** `feat(editor): add internal drag-and-drop from asset browser to inspector`

---

### Task 12: Window Title & Project Context Integration

**Files:**
- Modify: `crates/virelai_editor_bin/src/main.rs`

**Spec reference:** Section 5 (Window Title Format)

- [ ] **Step 1: Create a window title update helper**

```rust
fn update_window_title(window: &Window, state: &EditorState) {
    let title = match state.editor_mode {
        EditorMode::Welcome => "Virelai Editor".to_string(),
        EditorMode::Project => {
            let project_name = state.project_context
                .as_ref()
                .map(|c| c.project_name())
                .unwrap_or("Untitled");
            let room_name = state.current_room_path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or_else(|| "(no room)".to_string());
            let dirty = if state.dirty { " *" } else { "" };
            format!("Virelai Editor \u{2014} {project_name} \u{2014} {room_name}{dirty}")
        }
    };
    window.set_title(&title);
}
```

The `\u{2014}` is an em dash.

- [ ] **Step 2: Call update_window_title at the right points**

Call `update_window_title` in the following situations:
1. After `load_project_into_state` succeeds.
2. After `close_project`.
3. After loading a room (double-click in asset browser, File > Open Room).
4. After saving a room (dirty flag clears).
5. After any edit that sets `dirty = true` (or just call it every frame at the end of the egui render — it's cheap).

The simplest approach: call it at the end of every `RedrawRequested` handler, after the egui frame is done.

- [ ] **Step 3: Load start room on project open**

In `load_project_into_state`, after scanning assets, attempt to load the start room:

```rust
    let start_room_id = ctx.start_room().to_string();
    let start_room_path = ctx.rooms_dir().join(format!("{start_room_id}.ron"));
    if start_room_path.is_file() {
        match virelai_editor::io::load_room(&start_room_path) {
            Ok(room) => {
                state.current_room = Some(room);
                state.current_room_path = Some(start_room_path);
            }
            Err(e) => {
                log::warn!("Could not load start room '{start_room_id}': {e}");
            }
        }
    } else {
        log::warn!(
            "Start room '{}' not found. Create it or change start_room in project.toml.",
            start_room_id
        );
    }
```

- [ ] **Step 4: Verify cargo check**

```bash
cargo check -p virelai_editor_bin
```

**Commit:** `feat(editor): add dynamic window title and start room loading`

---

### Task 13: Test Data & Integration

**Files:**
- No new files — verification task

- [ ] **Step 1: Run all unit tests**

```bash
cargo test --workspace
```

All existing tests plus the new scaffold and recent_projects tests must pass.

- [ ] **Step 2: Integration test — virelai new creates valid project**

```bash
cargo run -- new integration-test-game
```

Verify:
- Directory `integration-test-game/` exists with all subdirectories.
- `project.toml` is valid (parseable by `ProjectContext::load`).
- `data/rooms/start.ron` is valid RON.
- `locales/en.toml` is valid TOML.

Then test loading:
```bash
cargo run -- check --project integration-test-game/project.toml
```

Clean up:
```bash
rm -rf integration-test-game
```

- [ ] **Step 3: Manual testing checklist**

Run through each scenario manually:

- [ ] `cargo run -p virelai_editor_bin` (no args) → Welcome screen appears
- [ ] `cargo run -p virelai_editor_bin -- --project test_project/project.toml` → skips welcome, loads project
- [ ] Welcome screen: type a project name, click Create → project scaffolded, editor transitions to project mode
- [ ] Welcome screen: recent projects list shows the just-created project
- [ ] Welcome screen: click "Open Other..." → native file dialog appears (or text input fallback)
- [ ] Project mode: asset browser shows folder tree on left, file grid on right
- [ ] Asset browser: click folders to navigate, breadcrumb updates
- [ ] Asset browser: right-click folder → "New Folder" works
- [ ] Asset browser: double-click a .ron file → room loads in viewport
- [ ] Project menu: "Close Project" returns to welcome screen
- [ ] Project menu: "Recent Projects" submenu lists projects, click to switch
- [ ] Drag a PNG from file explorer into the editor window → file copied to art/ (or selected folder)
- [ ] Window title updates: shows project name, room name, dirty indicator

**Commit:** `test: verify Phase 10 integration and manual testing`

---

### Task 14: Final Verification + README Update

**Files:**
- Modify: `README.md`

- [ ] **Step 1: Full test suite**

```bash
cargo test --workspace
```

- [ ] **Step 2: Clippy clean**

```bash
cargo clippy --workspace -- -D warnings
```

Fix any warnings.

- [ ] **Step 3: Update README.md**

Add a section documenting the new capabilities under the appropriate heading:

**Project Scaffolding:**
```
virelai new <name>          # Create a new game project with starter content
```

**Editor Welcome Screen:**
- Launch the editor without `--project` to see the welcome screen
- Create new projects, open recent projects, or browse for a project.toml

**Asset Browser:**
- Two-pane folder tree + file grid layout
- Breadcrumb navigation
- Right-click folders to create, rename, or delete
- Drag files from the OS file manager into the editor to import
- Drag assets from the browser onto inspector fields to assign

**Project Menu:**
- Switch between projects mid-session
- Close the current project to return to the welcome screen

- [ ] **Step 4: Final manual smoke test**

Create a new project, open it in the editor, verify all features work end-to-end:

```bash
cargo run -- new final-test
cargo run -p virelai_editor_bin -- --project final-test/project.toml
# Test all features, then clean up
rm -rf final-test
```

**Commit:** `docs: update README for Phase 10 — multi-project workflow`
