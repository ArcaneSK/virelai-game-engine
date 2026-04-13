# Phase 7a: Debug Overlay — Design Specification

**Date:** 2026-04-12
**Status:** Draft
**Depends on:** Phase 5 (Project & Assets)

## Overview

Phase 7a adds an in-game debug overlay and console to the Virelai engine. A new `virelai_debug` crate provides visualization of hotspots, walk grids, walk area polygons, exit zones, and performance stats. A text-based debug console allows runtime inspection and mutation of game state (flags, inventory, player position, room transitions). No new UI framework — everything renders via the existing BitmapFont + DrawCommand pipeline.

**Milestone:** Toggle debug overlay with ~ key to see hotspot regions, walk grid cells, walk area polygon edges, exit zones, and perf stats. Open debug console with ` key for command-line state inspection and mutation with tab completion and command history.

**Scope note:** This is Phase 7a (debug overlay only). Phase 7b (scene editor with egui) is a separate design cycle. Python console support deferred to Phase 8 — the Phase 7a console is Rust-only with built-in commands.

---

## 1. virelai_debug Crate Structure

**New crate** with four modules:

- `overlay.rs` — `DebugOverlay` struct with per-type toggles, free render functions for each visualization
- `console.rs` — `DebugConsole` struct with input buffer, output log, command history, tab completion, rendering
- `commands.rs` — command registry, parsing, `ConsoleAction` enum for game state mutations
- `perf.rs` — `PerfStats` struct updated each frame

**Dependencies:** `virelai_core` (for Vector2, Rect, Color) and `virelai_render` (for Renderer, BitmapFont, DrawCommand). No dependency on virelai_scene, virelai_dialog, virelai_inventory, or other game-logic crates. The overlay render functions accept `&mut Renderer` and `&BitmapFont` as concrete types — same pattern as verb bar/inventory panel from Phase 4. Game state is passed in as plain data (Vec, HashMap, etc.), not engine types.

### Cargo.toml

```toml
[dependencies]
virelai_core.workspace = true
virelai_render.workspace = true
log.workspace = true
```

---

## 2. Debug Overlay Visualization

Toggled by pressing tilde (~). Renders translucent colored overlays on top of the game world.

### Visualization Types

| Type | Color | What | Label |
|------|-------|------|-------|
| Hotspots | Semi-transparent green rectangles | Hotspot AABB regions | Hotspot ID text |
| Walk-to points | Small yellow dots | Hotspot walk_to positions | None |
| Walk grid | Blue (walkable) / Red (blocked) dots | Grid cell walkability | None |
| Walk area polygons | Cyan lines | Polygon edges | Walk area ID |
| Exit zones | Semi-transparent orange rectangles | Exit regions | Target room name |
| Player info | White text | Player position coordinates | Near player sprite |
| Perf stats | White text on dark bg | FPS, frame time, draw calls, textures | Top-right corner |

### DebugOverlay Struct

```
DebugOverlay {
    enabled: bool,
    show_hotspots: bool,       // default true
    show_walkgrid: bool,       // default true
    show_walkareas: bool,      // default true
    show_exits: bool,          // default true
    show_perf: bool,           // default true
    show_player_info: bool,    // default true
}
```

All sub-toggles default to `true` when overlay is enabled. Individual types can be toggled via the console `overlay <type>` command.

### Render Depths

- Overlay visualizations: depth 910–940 (above game UI at 900, below dialog at 980)
- Perf stats: depth 995 (always on top)
- Console: depth 998 (on top of everything except dialog)

### Line Drawing

The renderer only draws axis-aligned textured quads — `DrawCommand` has no rotation support. Lines are drawn as dotted lines: a series of small square quads placed along the path between two points. A helper function handles the geometry:

`draw_dotted_line(renderer, from: Vector2, to: Vector2, tex: usize, dot_size: f32, spacing: f32, depth: f32)`

Calculates the direction vector between the two points and places small square quads (e.g. 2x2 pixels) at regular intervals along the line. This trades visual polish for implementation simplicity — acceptable for debug visualization. This helper lives in the debug crate (not virelai_render) since it's a debug-specific concern.

### Colored Textures

The overlay needs several solid-color textures (1×1 pixels):
- Green (semi-transparent) — hotspot regions
- Yellow — walk-to dots
- Blue (semi-transparent) — walkable cells
- Red (semi-transparent) — blocked cells
- Cyan — walk area lines
- Orange (semi-transparent) — exit zones
- Dark gray (high opacity) — perf stats background, console background

These are created via `renderer.create_texture_rgba()` during initialization, similar to how the verb bar and inventory panel create their UI textures.

### Free Render Functions

Each visualization is a standalone function:

- `draw_hotspot_overlay(renderer, font, hotspots, walk_to_tex, hotspot_tex, depth)`
- `draw_walkgrid_overlay(renderer, grid, walkable_tex, blocked_tex, depth)`
- `draw_walkarea_overlay(renderer, font, walk_areas, line_tex, depth)`
- `draw_exit_overlay(renderer, font, exits, exit_tex, depth)`
- `draw_player_info(renderer, font, player_pos, depth)`
- `draw_perf_stats(renderer, font, stats, bg_tex, depth)`

---

## 3. Debug Console

Opened by pressing backtick (`) when the overlay is enabled. Text input with scrollable output log.

### Console UI Layout

- **Background** — semi-transparent dark panel covering bottom half of screen (depth 998)
- **Output log** — top portion of console area. Last 100 lines kept in buffer. Newest at bottom. Scrollable with mouse wheel when console is open.
- **Input line** — bottom of console area. `> ` prompt + typed text + blinking cursor (`_` toggles every 0.5s)

### DebugConsole Struct

```
DebugConsole {
    open: bool,
    input_buffer: String,
    output_lines: Vec<String>,        // max 100
    command_history: Vec<String>,
    history_index: Option<usize>,     // None = not browsing history
    cursor_visible: bool,
    cursor_timer: f32,
    completions: Vec<String>,         // current tab completion candidates
    completion_index: usize,
}
```

### Input Handling

While console is open, all keyboard input is captured (game world paused):

- **Character keys** → append to input_buffer
- **Backspace** → delete last character
- **Enter** → execute command, push to history, clear input, reset history_index
- **Up arrow** → previous history entry (history_index moves back)
- **Down arrow** → next history entry (or clear to current input)
- **Tab** → cycle through tab completions matching current input prefix
- **Escape or backtick** → close console
- **Mouse wheel** → scroll output log

### Tab Completion

Simple prefix matching. Sources for completions:
- Command names (help, flags, flag, inventory, item, teleport, room, hotspots, stats, reload, save, load, clear, overlay)
- Known flag names (from FlagStore.all_flags())
- Known item IDs (from Inventory.items())
- Known room IDs (from SceneManager room list)

The game loop provides these completion candidates to the console each frame. The console doesn't access game state directly.

### Commands

All commands return `(Vec<String>, ConsoleAction)` — output lines to display, and an optional mutation for the game loop to apply.

| Command | Args | Description | Action |
|---------|------|-------------|--------|
| `help` | | List all commands | None |
| `flags` | | List all flags and values | None |
| `flag set` | `<name> <true/false>` | Set a flag | SetFlag |
| `flag get` | `<name>` | Get a flag value | None |
| `inventory` | | List inventory items | None |
| `item add` | `<id>` | Add item to inventory | AddItem |
| `item remove` | `<id>` | Remove item from inventory | RemoveItem |
| `teleport` | `<x> <y>` | Move player to position | Teleport |
| `room` | | Show current room ID | None |
| `room goto` | `<id>` | Transition to room | ChangeRoom |
| `hotspots` | | List hotspots in current room | None |
| `stats` | | Show performance stats | None |
| `reload` | | Force hot-reload all assets | ForceReload |
| `save` | `<slot>` | Quick save to slot | Save |
| `load` | `<slot>` | Quick load from slot | Load |
| `clear` | | Clear output log | None |
| `overlay` | `<type>` | Toggle overlay type | ToggleOverlay |

### ConsoleAction Enum

```
enum ConsoleAction {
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
```

The game loop calls `console.execute(input, context)` → gets back `(output_lines, action)` → applies the action to game state. This keeps virelai_debug decoupled from all game systems.

### ConsoleContext

The console needs read access to game state for display commands (flags, inventory, hotspots). Instead of passing engine types, the game loop provides a simple data snapshot:

```
struct ConsoleContext {
    all_flags: Vec<(String, bool)>,
    inventory_items: Vec<String>,
    room_id: String,
    hotspot_names: Vec<(String, String)>,  // (id, name)
    player_pos: (f32, f32),
    perf: PerfStats,
    completion_candidates: Vec<String>,    // all known names for tab completion
}
```

Built fresh each time the console needs it (on command execution or tab completion). Lightweight — just cloned strings.

---

## 4. Performance Stats

### PerfStats Struct

```
PerfStats {
    fps: f32,
    frame_time_ms: f32,
    draw_calls: u32,
    texture_count: u32,
}
```

Updated each frame by the game loop:
- `fps` — calculated from frame time (1.0 / dt), smoothed with exponential moving average
- `frame_time_ms` — dt * 1000.0
- `draw_calls` — number of DrawCommands queued for the frame (available from renderer)
- `texture_count` — number of loaded textures (available from renderer)

The renderer needs two new accessor methods:
- `draw_call_count() -> usize` — returns `self.draw_queue.len()` (called before `render()` clears the queue)
- `texture_count() -> usize` — returns `self.textures.len()`

### Display Format

```
FPS: 60.0  Frame: 16.7ms
Draws: 42  Textures: 12
```

Rendered as two lines of text in the top-right corner with a dark background rectangle.

---

## 5. Game Loop Integration

### New App Fields

```
debug_overlay: DebugOverlay,
debug_console: DebugConsole,
perf_stats: PerfStats,
debug_color_textures: DebugColorTextures,  // holds texture indices for overlay colors
```

### DebugColorTextures

Created in `resumed()` after renderer init:

```
struct DebugColorTextures {
    green: usize,      // hotspot regions
    yellow: usize,     // walk-to dots
    blue: usize,       // walkable cells
    red: usize,        // blocked cells
    cyan: usize,       // walk area lines
    orange: usize,     // exit zones
    dark_bg: usize,    // console/perf background
}
```

Each is a 1×1 RGBA texture created via `renderer.create_texture_rgba()`.

### Input Handling

Input priority (checked in order):
1. If `debug_console.open` → console captures all keyboard input
2. If overlay enabled → ~ toggles overlay, ` opens console
3. Normal game input handling (existing InteractionMode logic)

### Per-Frame Flow

1. Update `perf_stats` (fps, frame_time from dt)
2. If console open → update cursor blink timer
3. Normal game update (movement, dialog, etc.)
4. Normal game rendering
5. If overlay enabled → call overlay render functions
6. If console open → call console render function
7. Update `perf_stats.draw_calls` and `texture_count` from renderer

### Key Bindings

- `~` (tilde / Backquote) — toggle debug overlay on/off
- `` ` `` (backtick / same key without shift) — toggle console (only when overlay is on)

Key binding resolution: Backquote (no shift) is the single toggle key. First press enables the overlay. When overlay is enabled, second press opens the console. When console is open, press Backquote again to close it. When overlay is on but console is closed, pressing Backquote cycles: overlay on → console open → console closed + overlay off. This avoids Shift detection entirely — one physical key, three states.

---

## 6. File Structure

```
crates/
  virelai_debug/
    Cargo.toml
    src/
      lib.rs              # Re-exports
      overlay.rs          # DebugOverlay struct, render functions
      console.rs          # DebugConsole struct, input handling, rendering
      commands.rs         # Command registry, ConsoleAction, ConsoleContext
      perf.rs             # PerfStats
    tests/
      commands_test.rs    # Command parsing and output tests
      console_test.rs     # Input buffer, history navigation tests
  virelai_render/src/
    renderer.rs           # Add draw_call_count(), texture_count() accessors
src/
  main.rs                 # Add debug state, toggle keys, render overlay, handle console actions
```

---

## 7. New Crate Dependencies

```toml
# Workspace root Cargo.toml additions:
virelai_debug = { path = "crates/virelai_debug" }

# Root binary dependencies addition:
virelai_debug = { workspace = true }
```

No new external dependencies. virelai_debug depends on virelai_core + virelai_render + log.

---

## 8. Error Handling

- Unknown console command → print "Unknown command: <name>. Type 'help' for a list."
- Invalid arguments → print usage hint (e.g., "Usage: flag set <name> <true/false>")
- Teleport to invalid position → allow it (debug tool, no guardrails)
- Room goto nonexistent room → print "Room '<id>' not found"
- Console action fails (e.g., load from empty slot) → print error message, no crash

---

## 9. Testing Strategy

**Unit tests (virelai_debug crate):**

`commands_test.rs`:
- Parse "help" → returns help text, action None
- Parse "flag set has_key true" → returns SetFlag action
- Parse "flag get has_key" → returns output with flag value
- Parse "teleport 100 200" → returns Teleport action
- Parse "item add rusty_key" → returns AddItem action
- Parse unknown command → returns error message
- Parse "overlay hotspots" → returns ToggleOverlay action
- Parse command with wrong arg count → returns usage hint

`console_test.rs`:
- Input buffer: append characters, backspace
- Command history: up/down navigation
- Tab completion: matches prefix, cycles through options
- Output log: max 100 lines, oldest removed

**Integration (manual testing):**
- ~ key toggles overlay on/off
- Hotspot rectangles visible at correct positions
- Walk grid cells colored correctly
- Walk area polygon edges drawn
- Exit zones visible with labels
- Perf stats visible in top-right
- Console opens/closes
- Type command → output appears
- "flag set test true" → flag is set (verify with "flags")
- "teleport 500 500" → player moves
- "item add rusty_key" → item appears in inventory
- Up/down arrows browse history
- Tab completes command names
