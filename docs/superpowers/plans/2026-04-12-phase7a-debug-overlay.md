# Phase 7a: Debug Overlay — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add in-game debug overlay (hotspot/walkgrid/walkarea/exit visualization, perf stats) and debug console (text commands for state inspection and mutation with history and tab completion).

**Architecture:** New virelai_debug crate with overlay rendering, console UI, command parsing, and perf tracking. Depends on virelai_core + virelai_render. Game loop integrates via Backquote key toggle, free render functions, and ConsoleAction dispatch.

**Tech Stack:** Rust 2021, existing wgpu renderer, BitmapFont for text, DrawCommand pipeline for overlays.

---

## File Structure

```
crates/
  virelai_debug/
    Cargo.toml
    src/
      lib.rs              # Re-exports
      overlay.rs          # DebugOverlay struct, DebugColorTextures, render functions, line-drawing helper
      console.rs          # DebugConsole struct, input handling, rendering
      commands.rs         # Command registry, ConsoleAction, ConsoleContext, parsing
      perf.rs             # PerfStats
    tests/
      commands_test.rs    # Command parsing and output tests
      console_test.rs     # Input buffer, history, tab completion tests
  virelai_render/src/
    renderer.rs           # Add draw_call_count(), texture_count() accessors
  virelai_input/src/
    input_state.rs        # Add Backspace key variant
  virelai_scene/src/
    walkgrid.rs           # Add origin() accessor
    hotspot.rs            # Add iter() to HotspotMap
    scene_manager.rs      # Add room_ids() accessor
src/
  main.rs                 # Add debug state, toggle key, overlay/console render, console action dispatch
```

---

### Task 1: Crate Setup & Dependencies

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Create: `crates/virelai_debug/Cargo.toml`
- Create: `crates/virelai_debug/src/lib.rs`
- Create: `crates/virelai_debug/src/overlay.rs`
- Create: `crates/virelai_debug/src/console.rs`
- Create: `crates/virelai_debug/src/commands.rs`
- Create: `crates/virelai_debug/src/perf.rs`

- [ ] **Step 1: Add virelai_debug to workspace members and dependencies**

Add to root `Cargo.toml`:
```toml
# [workspace] members -- add:
"crates/virelai_debug",

# [workspace.dependencies] -- add:
virelai_debug = { path = "crates/virelai_debug" }

# Root binary [dependencies] -- add:
virelai_debug = { workspace = true }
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
]
```

- [ ] **Step 2: Create virelai_debug crate**

```toml
# crates/virelai_debug/Cargo.toml
[package]
name = "virelai_debug"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
virelai_render.workspace = true
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_debug/src/lib.rs
pub mod overlay;
pub mod console;
pub mod commands;
pub mod perf;
```

Create stub files with minimal content to compile:
```rust
// crates/virelai_debug/src/overlay.rs
// DebugOverlay struct and render functions -- implemented in Tasks 6-7
```

```rust
// crates/virelai_debug/src/console.rs
// DebugConsole struct and input handling -- implemented in Task 5
```

```rust
// crates/virelai_debug/src/commands.rs
// Command registry, ConsoleAction, ConsoleContext -- implemented in Task 4
```

```rust
// crates/virelai_debug/src/perf.rs
// PerfStats -- implemented in Task 3
```

- [ ] **Step 3: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles (stub files contain only comments)

- [ ] **Step 4: Commit**

```bash
git add Cargo.toml crates/virelai_debug/
git commit -m "feat: scaffold virelai_debug crate with stub modules"
```

---

### Task 2: Renderer Accessors & Scene Accessors

**Files:**
- Modify: `crates/virelai_render/src/renderer.rs`
- Modify: `crates/virelai_scene/src/walkgrid.rs`
- Modify: `crates/virelai_scene/src/hotspot.rs`
- Modify: `crates/virelai_scene/src/scene_manager.rs`
- Modify: `crates/virelai_input/src/input_state.rs`
- Modify: `src/main.rs` (map_winit_key only)

- [ ] **Step 1: Add draw_call_count() and texture_count() to Renderer**

In `crates/virelai_render/src/renderer.rs`, add two methods to the `impl Renderer` block:

```rust
/// Returns the number of draw commands currently queued. Call before render() clears the queue.
pub fn draw_call_count(&self) -> usize {
    self.draw_queue.len()
}

/// Returns the number of loaded textures.
pub fn texture_count(&self) -> usize {
    self.textures.len()
}
```

These just return `.len()` on existing private fields `draw_queue: Vec<DrawCommand>` and `textures: Vec<GpuTexture>`.

- [ ] **Step 2: Add origin() accessor to WalkGrid**

In `crates/virelai_scene/src/walkgrid.rs`, add to the `impl WalkGrid` block next to the existing `width()`, `height()`, `cell_size()` accessors:

```rust
pub fn origin(&self) -> Vector2 { self.origin }
```

This is needed by the overlay to convert grid (x, y) cell indices to world positions for rendering.

- [ ] **Step 3: Add iter() to HotspotMap**

In `crates/virelai_scene/src/hotspot.rs`, add to the `impl HotspotMap` block:

```rust
/// Iterate over all hotspots.
pub fn iter(&self) -> std::slice::Iter<'_, Hotspot> {
    self.hotspots.iter()
}
```

The overlay needs to iterate all hotspots to draw their regions and labels. Currently `HotspotMap` only has `hotspot_at()` (point query) and `by_id()` (lookup by ID).

- [ ] **Step 4: Add room_ids() to SceneManager**

In `crates/virelai_scene/src/scene_manager.rs`, add to the `impl SceneManager` block:

```rust
/// Get all room IDs. Used by debug console for tab completion and room listing.
pub fn room_ids(&self) -> Vec<String> {
    self.rooms.keys().cloned().collect()
}
```

- [ ] **Step 5: Add Backspace key to InputState KeyCode enum and map_winit_key**

In `crates/virelai_input/src/input_state.rs`, add `Backspace` to the `KeyCode` enum (after the existing key variants, e.g. after `Backquote`):

```rust
Backspace,
```

In `src/main.rs`, add to the `map_winit_key` function:

```rust
WK::Backspace => KeyCode::Backspace,
```

This is needed for the debug console to handle text deletion. The existing `KeyCode` enum has no `Backspace` variant.

- [ ] **Step 6: Add scroll_factor parameter to BitmapFont::draw_text()**

The existing `BitmapFont::draw_text()` hardcodes `scroll_factor: 0.0` on all DrawCommands. World-space overlay labels (hotspot IDs, walk area IDs, player position text) need `scroll_factor: 1.0` to scroll with the camera.

In `crates/virelai_render/src/bitmap_font.rs`, update the signature:

```rust
// Current:
pub fn draw_text(&self, renderer: &mut Renderer, text: &str, position: Vector2, color: Color, scale: f32, depth: f32)
// New:
pub fn draw_text(&self, renderer: &mut Renderer, text: &str, position: Vector2, color: Color, scale: f32, depth: f32, scroll_factor: f32)
```

Update the implementation to use the `scroll_factor` parameter on each `DrawCommand` instead of the hardcoded `0.0`.

**Update ALL existing call sites in main.rs** that call `font.draw_text()` to pass the new parameter. Search for all existing calls and add `, 0.0` as the last argument (most existing UI text is screen-space). This includes verb bar labels, inventory text, dialog text, menu text, etc.

- [ ] **Step 7: Verify and commit**

Run: `cargo check --workspace`

```bash
git add crates/virelai_render/src/renderer.rs crates/virelai_render/src/bitmap_font.rs \
    crates/virelai_scene/src/walkgrid.rs \
    crates/virelai_scene/src/hotspot.rs crates/virelai_scene/src/scene_manager.rs \
    crates/virelai_input/src/input_state.rs src/main.rs
git commit -m "feat: add renderer/scene/input accessors for debug overlay"
```

---

### Task 3: PerfStats (TDD)

**Files:**
- Modify: `crates/virelai_debug/src/perf.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_debug/tests/perf_test.rs` with the following tests (or add `#[cfg(test)]` module in `perf.rs`):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_perf_stats_are_zeroed() {
        let stats = PerfStats::new();
        assert_eq!(stats.fps, 0.0);
        assert_eq!(stats.frame_time_ms, 0.0);
        assert_eq!(stats.draw_calls, 0);
        assert_eq!(stats.texture_count, 0);
    }

    #[test]
    fn update_calculates_fps_from_dt() {
        let mut stats = PerfStats::new();
        // 60 FPS = 16.67ms per frame
        stats.update(1.0 / 60.0, 42, 12);
        assert!((stats.fps - 60.0).abs() < 1.0);
        assert!((stats.frame_time_ms - 16.67).abs() < 0.1);
        assert_eq!(stats.draw_calls, 42);
        assert_eq!(stats.texture_count, 12);
    }

    #[test]
    fn fps_uses_exponential_moving_average() {
        let mut stats = PerfStats::new();
        // First update at 60 FPS
        stats.update(1.0 / 60.0, 10, 5);
        let fps_after_first = stats.fps;
        // Second update at 30 FPS
        stats.update(1.0 / 30.0, 10, 5);
        // Should be somewhere between 30 and 60 due to smoothing
        assert!(stats.fps > 30.0);
        assert!(stats.fps < fps_after_first);
    }

    #[test]
    fn update_with_zero_dt_does_not_panic() {
        let mut stats = PerfStats::new();
        stats.update(0.0, 0, 0);
        // fps should remain 0 or be handled gracefully
        assert!(stats.fps.is_finite());
    }
}
```

- [ ] **Step 2: Implement PerfStats**

```rust
// crates/virelai_debug/src/perf.rs

/// Performance statistics updated each frame.
#[derive(Debug, Clone, Copy)]
pub struct PerfStats {
    pub fps: f32,
    pub frame_time_ms: f32,
    pub draw_calls: u32,
    pub texture_count: u32,
}

/// Smoothing factor for exponential moving average (0.0-1.0).
/// Higher = more responsive, lower = smoother.
const EMA_ALPHA: f32 = 0.1;

impl PerfStats {
    pub fn new() -> Self {
        Self {
            fps: 0.0,
            frame_time_ms: 0.0,
            draw_calls: 0,
            texture_count: 0,
        }
    }

    /// Update stats for the current frame.
    /// - `dt` — frame delta time in seconds
    /// - `draw_calls` — number of DrawCommands queued this frame
    /// - `texture_count` — number of loaded textures
    pub fn update(&mut self, dt: f32, draw_calls: u32, texture_count: u32) {
        self.frame_time_ms = dt * 1000.0;
        self.draw_calls = draw_calls;
        self.texture_count = texture_count;

        if dt > 0.0 {
            let instant_fps = 1.0 / dt;
            if self.fps == 0.0 {
                self.fps = instant_fps;
            } else {
                self.fps = self.fps * (1.0 - EMA_ALPHA) + instant_fps * EMA_ALPHA;
            }
        }
    }
}

impl Default for PerfStats {
    fn default() -> Self {
        Self::new()
    }
}
```

- [ ] **Step 3: Verify tests pass**

Run: `cargo test -p virelai_debug`

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_debug/src/perf.rs
git commit -m "feat: implement PerfStats with EMA smoothing and tests"
```

---

### Task 4: ConsoleAction & Command Parsing (TDD)

**Files:**
- Modify: `crates/virelai_debug/src/commands.rs`
- Create: `crates/virelai_debug/tests/commands_test.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_debug/tests/commands_test.rs`:

```rust
use virelai_debug::commands::*;

fn test_context() -> ConsoleContext {
    ConsoleContext {
        all_flags: vec![
            ("has_key".to_string(), true),
            ("met_innkeeper".to_string(), false),
        ],
        inventory_items: vec!["rusty_key".to_string(), "lantern".to_string()],
        room_id: "tavern".to_string(),
        hotspot_names: vec![
            ("door".to_string(), "Wooden Door".to_string()),
            ("barrel".to_string(), "Old Barrel".to_string()),
        ],
        player_pos: (640.0, 500.0),
        perf: virelai_debug::perf::PerfStats::new(),
        completion_candidates: vec![],
    }
}

#[test]
fn parse_help_returns_help_text_and_no_action() {
    let ctx = test_context();
    let (output, action) = execute_command("help", &ctx);
    assert!(!output.is_empty());
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_flags_lists_all_flags() {
    let ctx = test_context();
    let (output, action) = execute_command("flags", &ctx);
    assert!(output.iter().any(|l| l.contains("has_key")));
    assert!(output.iter().any(|l| l.contains("met_innkeeper")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_flag_set_returns_set_flag_action() {
    let ctx = test_context();
    let (_, action) = execute_command("flag set has_key true", &ctx);
    assert!(matches!(action, ConsoleAction::SetFlag { ref key, value: true } if key == "has_key"));
}

#[test]
fn parse_flag_get_returns_flag_value() {
    let ctx = test_context();
    let (output, action) = execute_command("flag get has_key", &ctx);
    assert!(output.iter().any(|l| l.contains("true")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_inventory_lists_items() {
    let ctx = test_context();
    let (output, _) = execute_command("inventory", &ctx);
    assert!(output.iter().any(|l| l.contains("rusty_key")));
    assert!(output.iter().any(|l| l.contains("lantern")));
}

#[test]
fn parse_item_add_returns_add_item_action() {
    let ctx = test_context();
    let (_, action) = execute_command("item add golden_chalice", &ctx);
    assert!(matches!(action, ConsoleAction::AddItem { ref item_id } if item_id == "golden_chalice"));
}

#[test]
fn parse_item_remove_returns_remove_item_action() {
    let ctx = test_context();
    let (_, action) = execute_command("item remove rusty_key", &ctx);
    assert!(matches!(action, ConsoleAction::RemoveItem { ref item_id } if item_id == "rusty_key"));
}

#[test]
fn parse_teleport_returns_teleport_action() {
    let ctx = test_context();
    let (_, action) = execute_command("teleport 100 200", &ctx);
    assert!(matches!(action, ConsoleAction::Teleport { x, y } if (x - 100.0).abs() < 0.01 && (y - 200.0).abs() < 0.01));
}

#[test]
fn parse_room_shows_current_room() {
    let ctx = test_context();
    let (output, _) = execute_command("room", &ctx);
    assert!(output.iter().any(|l| l.contains("tavern")));
}

#[test]
fn parse_room_goto_returns_change_room_action() {
    let ctx = test_context();
    let (_, action) = execute_command("room goto cellar", &ctx);
    assert!(matches!(action, ConsoleAction::ChangeRoom { ref room_id } if room_id == "cellar"));
}

#[test]
fn parse_hotspots_lists_hotspot_names() {
    let ctx = test_context();
    let (output, _) = execute_command("hotspots", &ctx);
    assert!(output.iter().any(|l| l.contains("door") || l.contains("Wooden Door")));
}

#[test]
fn parse_reload_returns_force_reload_action() {
    let ctx = test_context();
    let (_, action) = execute_command("reload", &ctx);
    assert!(matches!(action, ConsoleAction::ForceReload));
}

#[test]
fn parse_save_returns_save_action() {
    let ctx = test_context();
    let (_, action) = execute_command("save 1", &ctx);
    assert!(matches!(action, ConsoleAction::Save { slot: 1 }));
}

#[test]
fn parse_load_returns_load_action() {
    let ctx = test_context();
    let (_, action) = execute_command("load 2", &ctx);
    assert!(matches!(action, ConsoleAction::Load { slot: 2 }));
}

#[test]
fn parse_overlay_returns_toggle_overlay_action() {
    let ctx = test_context();
    let (_, action) = execute_command("overlay hotspots", &ctx);
    assert!(matches!(action, ConsoleAction::ToggleOverlay { ref overlay_type } if overlay_type == "hotspots"));
}

#[test]
fn parse_unknown_command_returns_error() {
    let ctx = test_context();
    let (output, action) = execute_command("foobar", &ctx);
    assert!(output.iter().any(|l| l.contains("Unknown command")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_flag_set_wrong_args_returns_usage() {
    let ctx = test_context();
    let (output, action) = execute_command("flag set", &ctx);
    assert!(output.iter().any(|l| l.contains("Usage")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_teleport_wrong_args_returns_usage() {
    let ctx = test_context();
    let (output, action) = execute_command("teleport abc", &ctx);
    assert!(output.iter().any(|l| l.contains("Usage")));
    assert!(matches!(action, ConsoleAction::None));
}

#[test]
fn parse_stats_returns_perf_info() {
    let ctx = test_context();
    let (output, _) = execute_command("stats", &ctx);
    assert!(output.iter().any(|l| l.contains("FPS")));
}

#[test]
fn parse_clear_returns_none_action() {
    let ctx = test_context();
    let (_, action) = execute_command("clear", &ctx);
    // Clear is handled by the console itself, but the command still returns None
    assert!(matches!(action, ConsoleAction::None));
}
```

- [ ] **Step 2: Implement ConsoleAction, ConsoleContext, and execute_command()**

```rust
// crates/virelai_debug/src/commands.rs

use crate::perf::PerfStats;

/// Action returned from console commands for the game loop to apply.
#[derive(Debug, Clone)]
pub enum ConsoleAction {
    None,
    SetFlag { key: String, value: bool },
    AddItem { item_id: String },
    RemoveItem { item_id: String },
    Teleport { x: f32, y: f32 },
    ChangeRoom { room_id: String },
    ForceReload,
    Save { slot: usize },
    Load { slot: usize },
    ToggleOverlay { overlay_type: String },
}

/// Snapshot of game state for console display commands.
/// Built by the game loop each time a command executes. Plain data, no engine types.
pub struct ConsoleContext {
    pub all_flags: Vec<(String, bool)>,
    pub inventory_items: Vec<String>,
    pub room_id: String,
    pub hotspot_names: Vec<(String, String)>,  // (id, display_name)
    pub player_pos: (f32, f32),
    pub perf: PerfStats,
    pub completion_candidates: Vec<String>,
}

/// List of all known command names (for tab completion and help).
pub const COMMAND_NAMES: &[&str] = &[
    "help", "flags", "flag", "inventory", "item", "teleport",
    "room", "hotspots", "stats", "reload", "save", "load", "clear", "overlay",
];

/// Parse and execute a console command string.
/// Returns output lines to display and an action for the game loop.
pub fn execute_command(input: &str, ctx: &ConsoleContext) -> (Vec<String>, ConsoleAction) {
    let parts: Vec<&str> = input.trim().split_whitespace().collect();
    if parts.is_empty() {
        return (vec![], ConsoleAction::None);
    }

    match parts[0] {
        "help" => cmd_help(),
        "flags" => cmd_flags(ctx),
        "flag" => cmd_flag(&parts[1..], ctx),
        "inventory" => cmd_inventory(ctx),
        "item" => cmd_item(&parts[1..]),
        "teleport" => cmd_teleport(&parts[1..]),
        "room" => cmd_room(&parts[1..], ctx),
        "hotspots" => cmd_hotspots(ctx),
        "stats" => cmd_stats(ctx),
        "reload" => (vec!["Reloading assets...".to_string()], ConsoleAction::ForceReload),
        "save" => cmd_save(&parts[1..]),
        "load" => cmd_load(&parts[1..]),
        "clear" => (vec![], ConsoleAction::None),
        "overlay" => cmd_overlay(&parts[1..]),
        other => (
            vec![format!("Unknown command: '{}'. Type 'help' for a list.", other)],
            ConsoleAction::None,
        ),
    }
}
```

Then implement each `cmd_*` helper function. Each is a small function that parses arguments and returns `(Vec<String>, ConsoleAction)`. Key implementations:

- `cmd_help()` -- returns a line per command with description
- `cmd_flags(ctx)` -- iterates `ctx.all_flags`, formats "name = value" lines
- `cmd_flag(args, ctx)` -- handles "set <name> <bool>" and "get <name>" subcommands
- `cmd_item(args)` -- handles "add <id>" and "remove <id>" subcommands
- `cmd_teleport(args)` -- parses two f32 args, returns Teleport action
- `cmd_room(args, ctx)` -- no args = show current room; "goto <id>" = ChangeRoom action
- `cmd_hotspots(ctx)` -- iterates `ctx.hotspot_names`, formats "[id] name" lines
- `cmd_stats(ctx)` -- formats PerfStats as readable lines
- `cmd_save(args)` / `cmd_load(args)` -- parses slot number (usize)
- `cmd_overlay(args)` -- requires one arg (overlay type name), returns ToggleOverlay action

Invalid arguments return a `Usage: ...` hint line and `ConsoleAction::None`.

- [ ] **Step 3: Verify tests pass**

Run: `cargo test -p virelai_debug`

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_debug/src/commands.rs crates/virelai_debug/tests/commands_test.rs
git commit -m "feat: implement console command parsing with TDD"
```

---

### Task 5: DebugConsole Input & History (TDD)

**Files:**
- Modify: `crates/virelai_debug/src/console.rs`
- Create: `crates/virelai_debug/tests/console_test.rs`

- [ ] **Step 1: Write tests first**

Create `crates/virelai_debug/tests/console_test.rs`:

```rust
use virelai_debug::console::DebugConsole;

#[test]
fn new_console_is_closed_and_empty() {
    let console = DebugConsole::new();
    assert!(!console.is_open());
    assert!(console.input_buffer().is_empty());
}

#[test]
fn push_char_appends_to_input_buffer() {
    let mut console = DebugConsole::new();
    console.push_char('h');
    console.push_char('i');
    assert_eq!(console.input_buffer(), "hi");
}

#[test]
fn backspace_removes_last_character() {
    let mut console = DebugConsole::new();
    console.push_char('a');
    console.push_char('b');
    console.backspace();
    assert_eq!(console.input_buffer(), "a");
}

#[test]
fn backspace_on_empty_does_nothing() {
    let mut console = DebugConsole::new();
    console.backspace(); // should not panic
    assert!(console.input_buffer().is_empty());
}

#[test]
fn execute_clears_input_and_adds_to_history() {
    let mut console = DebugConsole::new();
    console.push_char('h');
    console.push_char('i');
    let input = console.take_input();
    assert_eq!(input, "hi");
    assert!(console.input_buffer().is_empty());
    assert_eq!(console.history_len(), 1);
}

#[test]
fn history_up_navigates_to_previous_entry() {
    let mut console = DebugConsole::new();
    // Add two commands to history
    console.push_char('a');
    let _ = console.take_input();
    console.push_char('b');
    let _ = console.take_input();

    console.history_up();
    assert_eq!(console.input_buffer(), "b");
    console.history_up();
    assert_eq!(console.input_buffer(), "a");
}

#[test]
fn history_down_navigates_forward() {
    let mut console = DebugConsole::new();
    console.push_char('a');
    let _ = console.take_input();
    console.push_char('b');
    let _ = console.take_input();

    console.history_up();
    console.history_up();
    assert_eq!(console.input_buffer(), "a");
    console.history_down();
    assert_eq!(console.input_buffer(), "b");
    console.history_down();
    assert!(console.input_buffer().is_empty());
}

#[test]
fn history_up_at_start_stays_at_oldest() {
    let mut console = DebugConsole::new();
    console.push_char('x');
    let _ = console.take_input();

    console.history_up();
    console.history_up();
    console.history_up(); // should not go past oldest
    assert_eq!(console.input_buffer(), "x");
}

#[test]
fn tab_complete_matches_prefix() {
    let mut console = DebugConsole::new();
    console.push_char('h');
    let candidates = vec![
        "help".to_string(), "hotspots".to_string(), "flags".to_string(),
    ];
    console.tab_complete(&candidates);
    let buf = console.input_buffer().to_string();
    assert!(buf == "help" || buf == "hotspots");
}

#[test]
fn tab_complete_cycles_through_matches() {
    let mut console = DebugConsole::new();
    console.push_char('h');
    let candidates = vec!["help".to_string(), "hotspots".to_string()];
    console.tab_complete(&candidates);
    let first = console.input_buffer().to_string();
    console.tab_complete(&candidates);
    let second = console.input_buffer().to_string();
    assert_ne!(first, second);
}

#[test]
fn output_lines_capped_at_100() {
    let mut console = DebugConsole::new();
    for i in 0..120 {
        console.push_output(&format!("line {}", i));
    }
    assert_eq!(console.output_lines().len(), 100);
    // Should have kept the most recent lines
    assert!(console.output_lines().last().unwrap().contains("119"));
}

#[test]
fn push_output_lines_adds_multiple() {
    let mut console = DebugConsole::new();
    console.push_output_lines(&["one".to_string(), "two".to_string()]);
    assert_eq!(console.output_lines().len(), 2);
}

#[test]
fn clear_output_empties_log() {
    let mut console = DebugConsole::new();
    console.push_output("hello");
    console.clear_output();
    assert!(console.output_lines().is_empty());
}
```

- [ ] **Step 2: Implement DebugConsole**

```rust
// crates/virelai_debug/src/console.rs

const MAX_OUTPUT_LINES: usize = 100;

/// Text-based debug console with input buffer, output log, history, and tab completion.
pub struct DebugConsole {
    open: bool,
    input_buffer: String,
    output_lines: Vec<String>,
    command_history: Vec<String>,
    history_index: Option<usize>,  // None = not browsing history
    cursor_visible: bool,
    cursor_timer: f32,
    completions: Vec<String>,
    completion_index: usize,
    completion_prefix: Option<String>,  // original prefix captured on first Tab press
}

impl DebugConsole {
    pub fn new() -> Self { /* ... */ }
    pub fn is_open(&self) -> bool { self.open }
    pub fn set_open(&mut self, open: bool) { self.open = open; }
    pub fn input_buffer(&self) -> &str { &self.input_buffer }
    pub fn output_lines(&self) -> &[String] { &self.output_lines }
    pub fn history_len(&self) -> usize { self.command_history.len() }

    pub fn push_char(&mut self, ch: char) {
        self.input_buffer.push(ch);
        self.completions.clear();
        self.completion_prefix = None; // Reset tab completion state on new input
    }

    pub fn backspace(&mut self) {
        self.input_buffer.pop();
        self.completions.clear();
        self.completion_prefix = None;
    }

    /// Take the current input, push it to history, clear input buffer.
    /// Returns the taken input string for command execution.
    pub fn take_input(&mut self) -> String {
        let input = std::mem::take(&mut self.input_buffer);
        if !input.trim().is_empty() {
            self.command_history.push(input.clone());
        }
        self.history_index = None;
        self.completions.clear();
        self.completion_prefix = None;
        input
    }

    pub fn history_up(&mut self) {
        if self.command_history.is_empty() { return; }
        let new_idx = match self.history_index {
            None => self.command_history.len() - 1,
            Some(0) => 0,
            Some(i) => i - 1,
        };
        self.history_index = Some(new_idx);
        self.input_buffer = self.command_history[new_idx].clone();
    }

    pub fn history_down(&mut self) {
        match self.history_index {
            None => {},
            Some(i) => {
                if i + 1 >= self.command_history.len() {
                    self.history_index = None;
                    self.input_buffer.clear();
                } else {
                    self.history_index = Some(i + 1);
                    self.input_buffer = self.command_history[i + 1].clone();
                }
            }
        }
    }

    pub fn tab_complete(&mut self, candidates: &[String]) {
        // On first Tab press, capture the original prefix before any replacement.
        // On subsequent Tab presses, reuse the stored prefix so cycling works
        // correctly (the completed text in input_buffer would be a wrong prefix).
        let prefix = match &self.completion_prefix {
            Some(p) => p.clone(),
            None => {
                let p = self.input_buffer.trim().to_string();
                self.completion_prefix = Some(p.clone());
                p
            }
        };

        let matches: Vec<&String> = candidates.iter()
            .filter(|c| c.starts_with(&prefix) && c.as_str() != prefix)
            .collect();
        if matches.is_empty() { return; }

        if self.completions.is_empty() || self.completions != matches.iter().map(|s| s.to_string()).collect::<Vec<_>>() {
            self.completions = matches.iter().map(|s| s.to_string()).collect();
            self.completion_index = 0;
        } else {
            self.completion_index = (self.completion_index + 1) % self.completions.len();
        }
        self.input_buffer = self.completions[self.completion_index].clone();
    }

    pub fn push_output(&mut self, line: &str) {
        self.output_lines.push(line.to_string());
        if self.output_lines.len() > MAX_OUTPUT_LINES {
            self.output_lines.remove(0);
        }
    }

    pub fn push_output_lines(&mut self, lines: &[String]) {
        for line in lines { self.push_output(line); }
    }

    pub fn clear_output(&mut self) {
        self.output_lines.clear();
    }

    /// Update cursor blink timer. Call each frame when console is open.
    pub fn update_cursor(&mut self, dt: f32) {
        self.cursor_timer += dt;
        if self.cursor_timer >= 0.5 {
            self.cursor_timer -= 0.5;
            self.cursor_visible = !self.cursor_visible;
        }
    }

    pub fn cursor_visible(&self) -> bool { self.cursor_visible }
}

impl Default for DebugConsole {
    fn default() -> Self { Self::new() }
}
```

- [ ] **Step 3: Verify tests pass**

Run: `cargo test -p virelai_debug`

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_debug/src/console.rs crates/virelai_debug/tests/console_test.rs
git commit -m "feat: implement DebugConsole with input, history, and tab completion"
```

---

### Task 6: DebugOverlay Struct & Toggle Logic

**Files:**
- Modify: `crates/virelai_debug/src/overlay.rs`

- [ ] **Step 1: Implement DebugOverlay struct**

```rust
// crates/virelai_debug/src/overlay.rs

use virelai_core::Vector2;
use virelai_render::renderer::Renderer;
use virelai_render::sprite::DrawCommand;
use virelai_core::Rect;

/// Holds toggle state for the debug overlay.
pub struct DebugOverlay {
    pub enabled: bool,
    pub show_hotspots: bool,
    pub show_walkgrid: bool,
    pub show_walkareas: bool,
    pub show_exits: bool,
    pub show_perf: bool,
    pub show_player_info: bool,
}

impl DebugOverlay {
    pub fn new() -> Self {
        Self {
            enabled: false,
            show_hotspots: true,
            show_walkgrid: true,
            show_walkareas: true,
            show_exits: true,
            show_perf: true,
            show_player_info: true,
        }
    }

    /// Toggle a specific overlay type by name. Returns true if recognized.
    pub fn toggle(&mut self, overlay_type: &str) -> bool {
        match overlay_type {
            "hotspots" => { self.show_hotspots = !self.show_hotspots; true }
            "walkgrid" => { self.show_walkgrid = !self.show_walkgrid; true }
            "walkareas" => { self.show_walkareas = !self.show_walkareas; true }
            "exits" => { self.show_exits = !self.show_exits; true }
            "perf" => { self.show_perf = !self.show_perf; true }
            "player" => { self.show_player_info = !self.show_player_info; true }
            _ => false,
        }
    }
}

impl Default for DebugOverlay {
    fn default() -> Self { Self::new() }
}
```

- [ ] **Step 2: Implement DebugColorTextures struct**

```rust
/// Indices into the renderer's texture array for debug overlay solid-color textures.
/// Each is a 1x1 RGBA texture created during initialization.
pub struct DebugColorTextures {
    pub green: usize,       // hotspot regions (semi-transparent green)
    pub yellow: usize,      // walk-to dots
    pub blue: usize,        // walkable cells (semi-transparent blue)
    pub red: usize,         // blocked cells (semi-transparent red)
    pub cyan: usize,        // walk area polygon lines
    pub orange: usize,      // exit zones (semi-transparent orange)
    pub dark_bg: usize,     // console/perf background (dark gray, high opacity)
}

impl DebugColorTextures {
    /// Create all debug color textures in the renderer. Call in resumed() after renderer init.
    pub fn new(renderer: &mut Renderer) -> Self {
        let make = |r: u8, g: u8, b: u8, a: u8| -> usize {
            let data = [r, g, b, a];
            renderer.create_texture_rgba(&data, 1, 1)
                .expect("Failed to create debug color texture")
        };
        Self {
            green:   make(0, 200, 0, 100),
            yellow:  make(255, 255, 0, 220),
            blue:    make(60, 100, 255, 120),
            red:     make(255, 50, 50, 120),
            cyan:    make(0, 255, 255, 200),
            orange:  make(255, 165, 0, 100),
            dark_bg: make(20, 20, 30, 220),
        }
    }
}
```

- [ ] **Step 3: Implement draw_dotted_line() helper**

The renderer only draws axis-aligned textured quads (no rotation support in `DrawCommand`). For polygon edges and other line visualizations, draw a series of small dots along the line path. This is a debug visualization -- visual precision is not critical.

```rust
/// Draw a dotted line from `from` to `to` using small squares along the path.
/// `tex` is a 1x1 color texture index. `dot_size` is the size of each dot.
/// `spacing` is the distance between dot centers.
pub fn draw_dotted_line(
    renderer: &mut Renderer,
    from: Vector2,
    to: Vector2,
    tex: usize,
    dot_size: f32,
    spacing: f32,
    depth: f32,
) {
    let delta = to - from;
    let length = delta.length();
    if length < 0.001 { return; }
    let dir = delta * (1.0 / length);
    let mut t = 0.0;
    while t <= length {
        let pos = Vector2::new(
            from.x + dir.x * t - dot_size * 0.5,
            from.y + dir.y * t - dot_size * 0.5,
        );
        renderer.draw(DrawCommand {
            texture_index: tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: pos,
            size: Vector2::new(dot_size, dot_size),
            depth,
            scroll_factor: 1.0, // World-space, scrolls with camera
        });
        t += spacing;
    }
}
```

- [ ] **Step 4: Verify and commit**

Run: `cargo check -p virelai_debug`

```bash
git add crates/virelai_debug/src/overlay.rs
git commit -m "feat: implement DebugOverlay struct, color textures, and dotted line helper"
```

---

### Task 7: Overlay Render Functions

**Files:**
- Modify: `crates/virelai_debug/src/overlay.rs`

All render functions are free functions that take `&mut Renderer`, `&BitmapFont`, relevant data as plain types, texture indices, and a depth value. They follow the same pattern as `draw_verb_bar()` and `draw_inventory_panel()` in main.rs.

- [ ] **Step 1: Implement draw_hotspot_overlay()**

Parameters: renderer, font, hotspots as `&[(Rect, String, Option<Vector2>)]` (region, id, walk_to), color textures, depth.

For each hotspot:
- Draw a semi-transparent green rect over the region (hotspot_tex)
- Draw the hotspot ID as white text at the top-left of the region
- If walk_to exists, draw a small yellow dot at that position (walk_to_tex)

```rust
pub fn draw_hotspot_overlay(
    renderer: &mut Renderer,
    font: &BitmapFont,
    hotspots: &[(Rect, String, Option<Vector2>)],
    hotspot_tex: usize,
    walk_to_tex: usize,
    depth: f32,
) {
    for (region, id, walk_to) in hotspots {
        // Green semi-transparent rect
        renderer.draw(DrawCommand {
            texture_index: hotspot_tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: Vector2::new(region.x, region.y),
            size: Vector2::new(region.width, region.height),
            depth,
            scroll_factor: 1.0,
        });
        // ID label (world-space, scrolls with camera)
        font.draw_text(
            renderer, id,
            Vector2::new(region.x + 2.0, region.y + 2.0),
            virelai_core::Color::WHITE, 1.0, depth + 1.0, 1.0,
        );
        // Walk-to dot
        if let Some(wt) = walk_to {
            renderer.draw(DrawCommand {
                texture_index: walk_to_tex,
                src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
                position: Vector2::new(wt.x - 3.0, wt.y - 3.0),
                size: Vector2::new(6.0, 6.0),
                depth: depth + 0.5,
                scroll_factor: 1.0,
            });
        }
    }
}
```

- [ ] **Step 2: Implement draw_walkgrid_overlay()**

Parameters: renderer, grid_width, grid_height, cell_size, origin (Vector2), walkable data as `&[bool]`, blue_tex, red_tex, depth.

Rather than accepting a `&WalkGrid` (which would require depending on virelai_scene), accept plain data that the game loop extracts from the WalkGrid.

For each cell, draw a small dot (3x3 px) colored blue (walkable) or red (blocked) at the cell center. Skip every Nth cell if the grid is very large to avoid excessive draw calls.

```rust
pub fn draw_walkgrid_overlay(
    renderer: &mut Renderer,
    grid_width: usize,
    grid_height: usize,
    cell_size: f32,
    origin: Vector2,
    walkable: &[bool],
    walkable_tex: usize,
    blocked_tex: usize,
    depth: f32,
) {
    // Skip cells if grid is large to limit draw calls
    let skip = if grid_width * grid_height > 5000 { 2 } else { 1 };
    let dot_size = 3.0;
    for gy in (0..grid_height).step_by(skip) {
        for gx in (0..grid_width).step_by(skip) {
            let is_walkable = walkable.get(gy * grid_width + gx).copied().unwrap_or(false);
            let tex = if is_walkable { walkable_tex } else { blocked_tex };
            let cx = origin.x + (gx as f32 + 0.5) * cell_size;
            let cy = origin.y + (gy as f32 + 0.5) * cell_size;
            renderer.draw(DrawCommand {
                texture_index: tex,
                src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
                position: Vector2::new(cx - dot_size * 0.5, cy - dot_size * 0.5),
                size: Vector2::new(dot_size, dot_size),
                depth,
                scroll_factor: 1.0,
            });
        }
    }
}
```

**Extracting walkable data in main.rs**: The game loop passes a `Vec<bool>` to this function. Extract it from WalkGrid:
```rust
// In game loop (Task 9), before calling draw_walkgrid_overlay:
let walkable_data: Vec<bool> = (0..grid.height())
    .flat_map(|y| (0..grid.width()).map(move |x| (x, y)))
    .map(|(x, y)| grid.is_walkable(x, y))
    .collect();
```

- [ ] **Step 3: Implement draw_walkarea_overlay()**

Parameters: renderer, font, walk_areas as `&[(String, Vec<(f32, f32)>)]` (id, polygon points), line_tex, depth.

For each walk area polygon, draw dotted lines between consecutive vertices (and closing edge from last to first). Label with the walk area ID near the first vertex.

```rust
pub fn draw_walkarea_overlay(
    renderer: &mut Renderer,
    font: &BitmapFont,
    walk_areas: &[(String, Vec<(f32, f32)>)],
    line_tex: usize,
    depth: f32,
) {
    for (id, polygon) in walk_areas {
        if polygon.len() < 2 { continue; }
        // Draw edges
        for i in 0..polygon.len() {
            let (ax, ay) = polygon[i];
            let (bx, by) = polygon[(i + 1) % polygon.len()];
            draw_dotted_line(
                renderer,
                Vector2::new(ax, ay),
                Vector2::new(bx, by),
                line_tex, 2.0, 4.0, depth,
            );
        }
        // Label at first vertex (world-space, scrolls with camera)
        if let Some(&(px, py)) = polygon.first() {
            font.draw_text(
                renderer, id,
                Vector2::new(px + 4.0, py - 12.0),
                virelai_core::Color::WHITE, 1.0, depth + 1.0, 1.0,
            );
        }
    }
}
```

- [ ] **Step 4: Implement draw_exit_overlay()**

Parameters: renderer, font, exits as `&[(Rect, String)]` (region, target_room), exit_tex, depth.

```rust
pub fn draw_exit_overlay(
    renderer: &mut Renderer,
    font: &BitmapFont,
    exits: &[(Rect, String)],
    exit_tex: usize,
    depth: f32,
) {
    for (region, target_room) in exits {
        renderer.draw(DrawCommand {
            texture_index: exit_tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: Vector2::new(region.x, region.y),
            size: Vector2::new(region.width, region.height),
            depth,
            scroll_factor: 1.0,
        });
        // Exit label (world-space, scrolls with camera)
        font.draw_text(
            renderer,
            &format!("-> {}", target_room),
            Vector2::new(region.x + 2.0, region.y + 2.0),
            virelai_core::Color::WHITE, 1.0, depth + 1.0, 1.0,
        );
    }
}
```

- [ ] **Step 5: Implement draw_player_info()**

```rust
pub fn draw_player_info(
    renderer: &mut Renderer,
    font: &BitmapFont,
    player_pos: Vector2,
    depth: f32,
) {
    let text = format!("({:.0}, {:.0})", player_pos.x, player_pos.y);
    // World-space, scrolls with camera
    font.draw_text(
        renderer, &text,
        Vector2::new(player_pos.x - 20.0, player_pos.y - 16.0),
        virelai_core::Color::WHITE, 1.0, depth, 1.0,
    );
}
```

- [ ] **Step 6: Implement draw_perf_stats()**

Renders in screen space (scroll_factor 0.0) in the top-right corner.

```rust
pub fn draw_perf_stats(
    renderer: &mut Renderer,
    font: &BitmapFont,
    stats: &crate::perf::PerfStats,
    bg_tex: usize,
    screen_width: f32,
    depth: f32,
) {
    let line1 = format!("FPS: {:.1}  Frame: {:.1}ms", stats.fps, stats.frame_time_ms);
    let line2 = format!("Draws: {}  Textures: {}", stats.draw_calls, stats.texture_count);
    let text = format!("{}\n{}", line1, line2);

    let scale = 1.5;
    let (tw, th) = font.measure_text(&text, scale);
    let padding = 6.0;
    let x = screen_width - tw - padding * 2.0 - 10.0;
    let y = 10.0;

    // Background rect
    renderer.draw(DrawCommand {
        texture_index: bg_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(x, y),
        size: Vector2::new(tw + padding * 2.0, th + padding * 2.0),
        depth,
        scroll_factor: 0.0,
    });

    // Text (screen-space, does not scroll)
    font.draw_text(
        renderer, &text,
        Vector2::new(x + padding, y + padding),
        virelai_core::Color::WHITE, scale, depth + 1.0, 0.0,
    );
}
```

Note: `draw_perf_stats` uses `scroll_factor: 0.0` on both the background DrawCommand and the text so it stays fixed on screen. All other overlay render functions use `scroll_factor: 1.0` because they render in world space.

- [ ] **Step 7: Verify and commit**

Run: `cargo check -p virelai_debug`

```bash
git add crates/virelai_debug/src/overlay.rs
git commit -m "feat: implement overlay render functions for hotspots, walkgrid, walkareas, exits, player info, perf stats"
```

---

### Task 8: Console Rendering

**Files:**
- Modify: `crates/virelai_debug/src/console.rs`

- [ ] **Step 1: Implement draw_console()**

Free function that renders the console UI. The console covers the bottom half of the screen with a semi-transparent dark background.

```rust
use virelai_core::{Color, Rect, Vector2};
use virelai_render::bitmap_font::BitmapFont;
use virelai_render::renderer::Renderer;
use virelai_render::sprite::DrawCommand;

/// Render the debug console.
/// `screen_width` and `screen_height` are the viewport dimensions.
pub fn draw_console(
    renderer: &mut Renderer,
    font: &BitmapFont,
    console: &DebugConsole,
    bg_tex: usize,
    screen_width: f32,
    screen_height: f32,
    depth: f32,
) {
    let console_height = screen_height * 0.5;
    let console_y = screen_height - console_height;
    let font_scale = 1.5;
    let line_height = font.glyph_height as f32 * font_scale;
    let padding = 8.0;

    // Background
    renderer.draw(DrawCommand {
        texture_index: bg_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(0.0, console_y),
        size: Vector2::new(screen_width, console_height),
        depth,
        scroll_factor: 0.0,
    });

    // Output lines (draw from bottom up, leaving room for input line)
    let input_y = screen_height - line_height - padding;
    let max_visible_lines = ((console_height - line_height - padding * 3.0) / line_height) as usize;
    let lines = console.output_lines();
    let start = lines.len().saturating_sub(max_visible_lines);

    for (i, line) in lines[start..].iter().enumerate() {
        let y = console_y + padding + i as f32 * line_height;
        // Screen-space, does not scroll
        font.draw_text(
            renderer, line,
            Vector2::new(padding, y),
            Color::WHITE, font_scale, depth + 1.0, 0.0,
        );
    }

    // Input line with prompt (screen-space, does not scroll)
    let cursor_char = if console.cursor_visible() { "_" } else { " " };
    let input_text = format!("> {}{}", console.input_buffer(), cursor_char);
    font.draw_text(
        renderer, &input_text,
        Vector2::new(padding, input_y),
        Color::WHITE, font_scale, depth + 1.0, 0.0,
    );
}
```

Note: All draw commands use `scroll_factor: 0.0` because the console is a screen-space UI element.

- [ ] **Step 2: Verify and commit**

Run: `cargo check -p virelai_debug`

```bash
git add crates/virelai_debug/src/console.rs
git commit -m "feat: implement console rendering with output log and input line"
```

---

### Task 9: Integration — Game Loop

**Files:**
- Modify: `src/main.rs`

This task modifies main.rs with targeted additions. The file is ~2700 lines -- do not rewrite the whole file. Apply focused edits to specific sections.

- [ ] **Step 1: Add new imports and fields to App**

Add imports at the top of `src/main.rs`:
```rust
use virelai_debug::overlay::{
    DebugOverlay, DebugColorTextures,
    draw_hotspot_overlay, draw_walkgrid_overlay, draw_walkarea_overlay,
    draw_exit_overlay, draw_player_info, draw_perf_stats,
};
use virelai_debug::console::{DebugConsole, draw_console};
use virelai_debug::commands::{ConsoleAction, ConsoleContext, COMMAND_NAMES, execute_command};
use virelai_debug::perf::PerfStats;
```

Add fields to the `App` struct (after the `menu_panel_tex` field block):
```rust
// Debug overlay
debug_overlay: DebugOverlay,
debug_console: DebugConsole,
perf_stats: PerfStats,
debug_color_textures: Option<DebugColorTextures>,
```

Note: `debug_color_textures` is `Option<DebugColorTextures>` because color textures are created in `resumed()` after the renderer is available, same pattern as `bitmap_font: Option<BitmapFont>`.

Initialize in `App::new()`:
```rust
debug_overlay: DebugOverlay::new(),
debug_console: DebugConsole::new(),
perf_stats: PerfStats::new(),
debug_color_textures: None,
```

- [ ] **Step 2: Create debug color textures in resumed()**

Add to `resumed()` after the bitmap font creation block (after `self.bitmap_font = Some(BitmapFont::new(renderer));`):

```rust
// Create debug overlay color textures
if let Some(renderer) = &mut self.renderer {
    self.debug_color_textures = Some(DebugColorTextures::new(renderer));
}
```

**Important room transition concern**: When `transition_to_room()` calls `renderer.clear_textures()`, all debug textures are destroyed along with game textures. The debug color textures must be re-created after `clear_textures()`. Add to `transition_to_room()` after the existing texture re-creation block:

```rust
// Re-create debug color textures (clear_textures destroyed them)
if let Some(renderer) = &mut self.renderer {
    self.debug_color_textures = Some(DebugColorTextures::new(renderer));
}
```

Also re-create the bitmap font reference for the debug module (already handled -- the existing code re-creates `self.bitmap_font` in `transition_to_room()`).

- [ ] **Step 3: Add Backquote key toggle and console input handling**

Add to the input handling section in `RedrawRequested`, **before** the existing Escape handling block. This must be checked first so the console can capture input before the game processes it.

```rust
// -- Debug overlay / console toggle (Backquote key) --
if self.input.is_key_pressed(KeyCode::Backquote) && !self.debug_console.is_open() {
    // Cycle: off -> overlay on -> (next press opens console, handled below)
    // When overlay is off, turn it on
    // When overlay is on and console is closed, open console
    if !self.debug_overlay.enabled {
        self.debug_overlay.enabled = true;
        log::info!("Debug overlay enabled");
    } else {
        // Overlay already on -> open console
        self.debug_console.set_open(true);
        log::info!("Debug console opened");
    }
}

// Console captures all keyboard input when open
if self.debug_console.is_open() {
    // Backquote or Escape closes console
    if self.input.is_key_pressed(KeyCode::Backquote) || self.input.is_key_pressed(KeyCode::Escape) {
        self.debug_console.set_open(false);
        self.debug_overlay.enabled = false;
        log::info!("Debug console and overlay closed");
    }
    // Enter executes command
    else if self.input.is_key_pressed(KeyCode::Enter) {
        let input = self.debug_console.take_input();
        if !input.trim().is_empty() {
            self.debug_console.push_output(&format!("> {}", input));
            let ctx = self.build_console_context();
            let (output, action) = execute_command(&input, &ctx);
            if input.trim() == "clear" {
                self.debug_console.clear_output();
            } else {
                self.debug_console.push_output_lines(&output);
            }
            self.apply_console_action(action);
        }
    }
    // Backspace
    else if self.input.is_key_pressed(KeyCode::Backspace) {
        self.debug_console.backspace();
    }
    // History navigation
    else if self.input.is_key_pressed(KeyCode::ArrowUp) {
        self.debug_console.history_up();
    }
    else if self.input.is_key_pressed(KeyCode::ArrowDown) {
        self.debug_console.history_down();
    }
    // Tab completion
    else if self.input.is_key_pressed(KeyCode::Tab) {
        let candidates = self.build_completion_candidates();
        self.debug_console.tab_complete(&candidates);
    }
    // Character input: map held keys to ASCII characters
    else {
        // Map letter keys (A-Z)
        for key in [
            KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyC, KeyCode::KeyD,
            KeyCode::KeyE, KeyCode::KeyF, KeyCode::KeyG, KeyCode::KeyH,
            KeyCode::KeyI, KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL,
            KeyCode::KeyM, KeyCode::KeyN, KeyCode::KeyO, KeyCode::KeyP,
            KeyCode::KeyQ, KeyCode::KeyR, KeyCode::KeyS, KeyCode::KeyT,
            KeyCode::KeyU, KeyCode::KeyV, KeyCode::KeyW, KeyCode::KeyX,
            KeyCode::KeyY, KeyCode::KeyZ,
        ] {
            if self.input.is_key_pressed(key) {
                let ch = debug_key_to_char(key);
                if let Some(c) = ch {
                    self.debug_console.push_char(c);
                }
            }
        }
        // Map digit keys (0-9)
        for key in [
            KeyCode::Digit0, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3,
            KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7,
            KeyCode::Digit8, KeyCode::Digit9,
        ] {
            if self.input.is_key_pressed(key) {
                let ch = debug_key_to_char(key);
                if let Some(c) = ch {
                    self.debug_console.push_char(c);
                }
            }
        }
        // Space
        if self.input.is_key_pressed(KeyCode::Space) {
            self.debug_console.push_char(' ');
        }
    }

    // Update cursor blink
    self.debug_console.update_cursor(dt);

    // Skip normal game input when console is open
    // (handled by guard below -- the existing input handling checks mode)
}
```

The key input must **block** normal game handling when the console is open. Wrap the existing game input section (from the `// -- Escape handling --` comment through to `// -- Path following --`) in a guard:

```rust
if !self.debug_console.is_open() {
    // ... existing Escape handling, F5/F9, Tab, mouse input, mode handling ...
}
```

- [ ] **Step 4: Add helper functions**

Add to `impl App`:

```rust
/// Build a ConsoleContext snapshot from current game state.
fn build_console_context(&self) -> ConsoleContext {
    let all_flags: Vec<(String, bool)> = self.flags.all_flags()
        .iter()
        .map(|(k, v)| (k.clone(), *v))
        .collect();

    let hotspot_names: Vec<(String, String)> = self.hotspot_map
        .as_ref()
        .map(|hm| hm.iter().map(|hs| (hs.id.clone(), hs.name.clone())).collect())
        .unwrap_or_default();

    ConsoleContext {
        all_flags,
        inventory_items: self.inventory.items().to_vec(),
        room_id: self.scene_manager.current_room_id().unwrap_or("").to_string(),
        hotspot_names,
        player_pos: (self.player_pos.x, self.player_pos.y),
        perf: self.perf_stats,
        completion_candidates: self.build_completion_candidates(),
    }
}

/// Build tab completion candidates from all known names.
fn build_completion_candidates(&self) -> Vec<String> {
    let mut candidates: Vec<String> = COMMAND_NAMES.iter().map(|s| s.to_string()).collect();
    // Add flag names
    for (key, _) in self.flags.all_flags() {
        candidates.push(key.clone());
    }
    // Add inventory item IDs
    for item_id in self.inventory.items() {
        candidates.push(item_id.clone());
    }
    // Add room IDs
    for room_id in self.scene_manager.room_ids() {
        candidates.push(room_id);
    }
    candidates
}

/// Apply a ConsoleAction to game state.
fn apply_console_action(&mut self, action: ConsoleAction) {
    match action {
        ConsoleAction::None => {}
        ConsoleAction::SetFlag { key, value } => {
            self.flags.set(&key, value);
            self.debug_console.push_output(&format!("Set flag '{}' = {}", key, value));
        }
        ConsoleAction::AddItem { item_id } => {
            self.inventory.add(&item_id);
            self.debug_console.push_output(&format!("Added item '{}'", item_id));
        }
        ConsoleAction::RemoveItem { item_id } => {
            self.inventory.remove(&item_id);
            self.debug_console.push_output(&format!("Removed item '{}'", item_id));
        }
        ConsoleAction::Teleport { x, y } => {
            self.player_pos = Vector2::new(x, y);
            self.path_follower = None;
            self.debug_console.push_output(&format!("Teleported to ({}, {})", x, y));
        }
        ConsoleAction::ChangeRoom { room_id } => {
            if self.scene_manager.has_room(&room_id) {
                self.transition_to_room(&room_id, "console");
                self.debug_console.push_output(&format!("Changed to room '{}'", room_id));
            } else {
                self.debug_console.push_output(&format!("Room '{}' not found", room_id));
            }
        }
        ConsoleAction::ForceReload => {
            self.setup_room();
            self.debug_console.push_output("Assets reloaded");
        }
        ConsoleAction::Save { slot } => {
            self.perform_save(slot);
            self.debug_console.push_output(&format!("Saved to slot {}", slot));
        }
        ConsoleAction::Load { slot } => {
            self.perform_load(slot);
            self.debug_console.push_output(&format!("Loaded from slot {}", slot));
        }
        ConsoleAction::ToggleOverlay { overlay_type } => {
            if self.debug_overlay.toggle(&overlay_type) {
                self.debug_console.push_output(&format!("Toggled overlay '{}'", overlay_type));
            } else {
                self.debug_console.push_output(&format!(
                    "Unknown overlay type '{}'. Valid: hotspots, walkgrid, walkareas, exits, perf, player",
                    overlay_type
                ));
            }
        }
    }
}
```

Add the key-to-char helper as a free function:

```rust
/// Map a KeyCode to a lowercase ASCII character for debug console input.
fn debug_key_to_char(key: KeyCode) -> Option<char> {
    match key {
        KeyCode::KeyA => Some('a'), KeyCode::KeyB => Some('b'), KeyCode::KeyC => Some('c'),
        KeyCode::KeyD => Some('d'), KeyCode::KeyE => Some('e'), KeyCode::KeyF => Some('f'),
        KeyCode::KeyG => Some('g'), KeyCode::KeyH => Some('h'), KeyCode::KeyI => Some('i'),
        KeyCode::KeyJ => Some('j'), KeyCode::KeyK => Some('k'), KeyCode::KeyL => Some('l'),
        KeyCode::KeyM => Some('m'), KeyCode::KeyN => Some('n'), KeyCode::KeyO => Some('o'),
        KeyCode::KeyP => Some('p'), KeyCode::KeyQ => Some('q'), KeyCode::KeyR => Some('r'),
        KeyCode::KeyS => Some('s'), KeyCode::KeyT => Some('t'), KeyCode::KeyU => Some('u'),
        KeyCode::KeyV => Some('v'), KeyCode::KeyW => Some('w'), KeyCode::KeyX => Some('x'),
        KeyCode::KeyY => Some('y'), KeyCode::KeyZ => Some('z'),
        KeyCode::Digit0 => Some('0'), KeyCode::Digit1 => Some('1'), KeyCode::Digit2 => Some('2'),
        KeyCode::Digit3 => Some('3'), KeyCode::Digit4 => Some('4'), KeyCode::Digit5 => Some('5'),
        KeyCode::Digit6 => Some('6'), KeyCode::Digit7 => Some('7'), KeyCode::Digit8 => Some('8'),
        KeyCode::Digit9 => Some('9'),
        KeyCode::Space => Some(' '),
        _ => None,
    }
}
```

- [ ] **Step 5: Add debug overlay rendering to the draw section**

In the `// -- Draw --` section, add after the existing rendering (after the cursor indicator / selected item indicator, before `renderer.render(&self.camera)`):

```rust
// -- Debug overlay rendering --
if self.debug_overlay.enabled {
    if let Some(ref colors) = self.debug_color_textures {
        if let Some(font) = &self.bitmap_font {
            // Hotspot overlay
            if self.debug_overlay.show_hotspots {
                let hotspot_data: Vec<(Rect, String, Option<Vector2>)> = self.hotspot_map
                    .as_ref()
                    .map(|hm| hm.iter().map(|hs| (hs.region, hs.id.clone(), hs.walk_to)).collect())
                    .unwrap_or_default();
                draw_hotspot_overlay(
                    renderer, font, &hotspot_data,
                    colors.green, colors.yellow, 920.0,
                );
            }

            // Walk grid overlay
            if self.debug_overlay.show_walkgrid {
                if let Some(ref grid) = self.walk_grid {
                    let w = grid.width();
                    let h = grid.height();
                    let walkable_data: Vec<bool> = (0..h)
                        .flat_map(|y| (0..w).map(move |x| (x, y)))
                        .map(|(x, y)| grid.is_walkable(x, y))
                        .collect();
                    draw_walkgrid_overlay(
                        renderer, w, h, grid.cell_size(), grid.origin(),
                        &walkable_data, colors.blue, colors.red, 915.0,
                    );
                }
            }

            // Walk area overlay
            if self.debug_overlay.show_walkareas {
                if let Some(room) = self.scene_manager.current_room() {
                    let wa_data: Vec<(String, Vec<(f32, f32)>)> = room.walk_areas.iter()
                        .map(|wa| (wa.id.clone(), wa.polygon.clone()))
                        .collect();
                    draw_walkarea_overlay(renderer, font, &wa_data, colors.cyan, 925.0);
                }
            }

            // Exit overlay
            if self.debug_overlay.show_exits {
                if let Some(room) = self.scene_manager.current_room() {
                    let exit_data: Vec<(Rect, String)> = room.exits.iter()
                        .map(|e| (
                            Rect::new(e.region.0, e.region.1, e.region.2, e.region.3),
                            e.target_room.clone(),
                        ))
                        .collect();
                    draw_exit_overlay(renderer, font, &exit_data, colors.orange, 930.0);
                }
            }

            // Player info
            if self.debug_overlay.show_player_info {
                draw_player_info(renderer, font, self.player_pos, 935.0);
            }

            // Perf stats (always screen-space)
            if self.debug_overlay.show_perf {
                draw_perf_stats(
                    renderer, font, &self.perf_stats,
                    colors.dark_bg, 1280.0, 995.0,
                );
            }
        }
    }
}

// Debug console rendering
if self.debug_console.is_open() {
    if let Some(ref colors) = self.debug_color_textures {
        if let Some(font) = &self.bitmap_font {
            draw_console(
                renderer, font, &self.debug_console,
                colors.dark_bg, 1280.0, 720.0, 998.0,
            );
        }
    }
}
```

- [ ] **Step 6: Update perf stats each frame**

Add near the beginning of the `RedrawRequested` block, after the timing section (after `self.last_time = now;`):

```rust
// Update perf stats (draw_calls from last frame, texture_count current)
if let Some(renderer) = &self.renderer {
    let draw_calls = renderer.draw_call_count() as u32;
    let texture_count = renderer.texture_count() as u32;
    self.perf_stats.update(dt, draw_calls, texture_count);
}
```

Note: `draw_call_count()` returns the count from the **previous** frame (since `render()` clears the queue). This is fine -- perf stats show last frame's data.

- [ ] **Step 7: Verify and commit**

Run: `cargo check --workspace`

```bash
git add src/main.rs
git commit -m "feat: integrate debug overlay, console, and perf stats into game loop"
```

---

### Task 10: Final Verification

**Files:** None (verification only)

- [ ] **Step 1: Run full test suite**

```bash
cargo test --workspace
```

Expected: All tests pass (existing tests + new commands/console tests).

- [ ] **Step 2: Run clippy**

```bash
cargo clippy --workspace -- -D warnings
```

Fix any warnings (common: unused imports, unnecessary clones, missing Default impls).

- [ ] **Step 3: Manual testing checklist**

Run the game with `cargo run` and verify:

1. Press Backquote (`` ` ``) -- debug overlay appears (green hotspot rects, blue/red walk grid dots, cyan polygon edges, orange exit zones, player position text, FPS counter)
2. Press Backquote again -- debug console opens (dark panel on bottom half, `> ` prompt with blinking cursor)
3. Type `help` + Enter -- command list appears in output
4. Type `flags` + Enter -- lists all flags
5. Type `flag set test_flag true` + Enter -- sets flag (verify with `flags`)
6. Type `inventory` + Enter -- lists items
7. Type `item add rusty_key` + Enter -- adds item (verify with `inventory`)
8. Type `teleport 200 300` + Enter -- player moves
9. Type `stats` + Enter -- shows perf stats
10. Press Up arrow -- previous command recalled
11. Press Down arrow -- returns to empty input
12. Type `h` then press Tab -- completes to `help` or `hotspots`
13. Press Tab again -- cycles to next match
14. Type `overlay walkgrid` + Enter -- walk grid dots disappear
15. Type `overlay walkgrid` + Enter again -- walk grid dots reappear
16. Press Backquote -- console and overlay close
17. Verify game input works normally after closing overlay
18. Transition to another room -- debug textures re-created, overlay still works

- [ ] **Step 4: Commit any fixes**

```bash
git add -A
git commit -m "fix: address clippy warnings and test failures in debug overlay"
```

---

## Key Design Decisions

1. **No rotation in DrawCommand**: The sprite pipeline has no rotation support. Walk area polygon edges are drawn as dotted lines (series of small quads) instead of rotated thin rectangles. This trades visual polish for implementation simplicity -- acceptable for debug tools.

2. **Plain data passed to render functions**: virelai_debug does not depend on virelai_scene. The game loop extracts hotspot/grid/exit data as Vec/slice of plain types and passes it to the overlay render functions. This keeps the crate dependency graph clean.

3. **Single Backquote key cycles three states**: off -> overlay on -> console open -> everything off. No Shift detection needed. The key is already mapped as `KeyCode::Backquote`.

4. **Console captures all keyboard input**: When open, the console blocks game input. This prevents walking while typing. The ASCII-only key mapping via `debug_key_to_char()` is sufficient for a debug tool.

5. **Backspace added to KeyCode enum**: The existing `KeyCode` enum had no `Backspace` variant. Added it along with the winit mapping. This is the minimal change needed for console text editing.

6. **WalkGrid walkable data extracted as Vec<bool>**: Rather than adding a public `walkable()` slice accessor to WalkGrid (which would expose internal layout), the game loop iterates `is_walkable(x, y)` to build a flat bool array. This keeps the WalkGrid API unchanged except for the `origin()` accessor.

7. **Debug textures re-created on room transition**: `transition_to_room()` calls `renderer.clear_textures()` which destroys all textures. Debug color textures must be re-created afterward, same as the bitmap font and sprite textures.

8. **Perf stats use previous frame's draw call count**: `draw_call_count()` is called at the start of the frame, before new draws are queued. This means it reflects the previous frame's count. This is standard for perf displays and avoids needing to call it at a specific point in the render pipeline.
