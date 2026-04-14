# Phase 8: Python Scripting — Design Specification

**Date:** 2026-04-13
**Status:** Draft
**Depends on:** Phase 5 (Project & Assets), Phase 7 (Dev Tools)

## Overview

Phase 8 adds Python scripting to the Virelai engine. A new `virelai_script` crate provides a `ScriptRuntime` trait with two implementations: PyO3 (CPython, default for desktop) and RustPython (embedded, for WASM) behind feature flags. Scripts subscribe to engine events via `@on_event` decorators and interact with game systems through a `ctx` object. All mutations are queued as `ScriptAction`s and applied by the game loop after dispatch. Hot reload for `.py` files via the existing FileWatcher. Debug console extended with `py` command. Editor gets a Scripts tab and hotspot script attachment.

**Milestone:** Python scripts subscribe to events, manipulate inventory, trigger dialog, control camera/player/animation, draw overlay text and rects. Editor Scripts tab shows handler registry, attaches scripts to hotspots, opens external IDE. Debug console executes Python. Hot reload on `.py` file change. Both PyO3 and RustPython runtimes behind feature flags.

**Deferred:** Mini-game framework, SFX playback (no SFX system yet), per-character voice control (Phase 10).

---

## 1. virelai_script Crate Architecture

**New crate** with seven modules:

- `runtime.rs` — `ScriptRuntime` trait
- `pyo3_runtime.rs` — PyO3/CPython implementation (feature `pyo3`, default)
- `rustpython_runtime.rs` — RustPython implementation (feature `rustpython`)
- `api.rs` — `EngineContext` (`ctx` object) with sub-API structs
- `actions.rs` — `ScriptAction` enum
- `loader.rs` — script discovery, loading, hot reload lifecycle
- `decorators.rs` — event handler registry

### ScriptRuntime Trait

```
trait ScriptRuntime: Send {
    fn load_script(&mut self, path: &Path) -> Result<(), String>;
    fn reload_script(&mut self, path: &Path) -> Result<(), String>;
    fn dispatch_event(&mut self, event_name: &str, event_data: &EventData) -> Vec<ScriptAction>;
    fn evaluate(&mut self, code: &str) -> Result<String, String>;
    fn registered_handlers(&self) -> Vec<(String, String)>;  // (event_name, script_path)
}
```

Two implementations behind feature flags:
- `pyo3` feature (default) → `PyO3Runtime` using CPython via PyO3. Requires Python installed on the system.
- `rustpython` feature → `RustPythonRuntime` using the `rustpython-vm` crate. No external Python needed. Works on WASM.

Only one feature should be active at a time. The engine binary selects which runtime to use at compile time.

### Action Queue Pattern

Script handlers don't mutate engine state directly. When a handler calls `ctx.flags.set("key", True)`, it appends a `ScriptAction::SetFlag` to a thread-local action buffer. After all handlers for an event finish, the game loop collects and applies the actions. If a handler throws an exception, its pending actions are discarded.

This pattern:
- Keeps the game loop synchronous and deterministic
- Prevents scripts from corrupting engine state on error
- Matches the existing `ConsoleAction` pattern from the debug console

### Dependencies

```toml
# crates/virelai_script/Cargo.toml
[dependencies]
virelai_core.workspace = true
log.workspace = true

[features]
default = ["pyo3"]
pyo3 = ["dep:pyo3"]
rustpython = ["dep:rustpython-vm"]

[dependencies.pyo3]
version = "0.23"
features = ["auto-initialize"]
optional = true

[dependencies.rustpython-vm]
version = "0.4"
optional = true
```

---

## 2. Python API Surface (`ctx` object)

Scripts receive an `EngineContext` object as `ctx`. Sub-APIs:

### ctx.flags — Game Flags

| Method | Returns | Action |
|--------|---------|--------|
| `ctx.flags.get(name)` | `bool` | Read from snapshot |
| `ctx.flags.set(name, value)` | — | Queue `SetFlag` |
| `ctx.flags.all()` | `dict` | Read from snapshot |

### ctx.inventory — Player Items

| Method | Returns | Action |
|--------|---------|--------|
| `ctx.inventory.add(item_id)` | — | Queue `AddItem` |
| `ctx.inventory.remove(item_id)` | — | Queue `RemoveItem` |
| `ctx.inventory.has(item_id)` | `bool` | Read from snapshot |
| `ctx.inventory.items()` | `list` | Read from snapshot |

### ctx.dialog — Dialog Control

| Method | Returns | Action |
|--------|---------|--------|
| `ctx.dialog.start(character_id, start_node="greeting")` | — | Queue `StartDialog` |
| `ctx.dialog.current_node()` | `dict or None` | Read from snapshot |
| `ctx.dialog.is_active()` | `bool` | Read from snapshot |

### ctx.scene — Room & Hotspot Access

| Method | Returns | Action |
|--------|---------|--------|
| `ctx.scene.current_room()` | `str` | Read from snapshot |
| `ctx.scene.go_to_room(room_id)` | — | Queue `GoToRoom` |
| `ctx.scene.get_hotspot(hotspot_id)` | `dict or None` | Read from snapshot |
| `ctx.scene.hotspot_names()` | `list` | Read from snapshot |

### ctx.camera — Camera Control

| Method | Returns | Action |
|--------|---------|--------|
| `ctx.camera.position()` | `(float, float)` | Read from snapshot |
| `ctx.camera.set_position(x, y)` | — | Queue `SetCameraPosition` |
| `ctx.camera.set_follow_speed(speed)` | — | Queue `SetCameraFollowSpeed` |

### ctx.audio — Music

| Method | Returns | Action |
|--------|---------|--------|
| `ctx.audio.play_music(path)` | — | Queue `PlayMusic` |
| `ctx.audio.stop_music()` | — | Queue `StopMusic` |

SFX (`play_sound`) is a stub that logs a warning — no SFX system exists yet.

### ctx.animation — Character Animation

| Method | Returns | Action |
|--------|---------|--------|
| `ctx.animation.set_state(state_name)` | — | Queue `SetAnimationState` |
| `ctx.animation.current_state()` | `str` | Read from snapshot |

### ctx.player — Player State

| Method | Returns | Action |
|--------|---------|--------|
| `ctx.player.position()` | `(float, float)` | Read from snapshot |
| `ctx.player.set_position(x, y)` | — | Queue `SetPlayerPosition` |
| `ctx.player.walk_to(x, y)` | — | Queue `WalkPlayerTo` |

### ctx.draw — Overlay Drawing

| Method | Returns | Action |
|--------|---------|--------|
| `ctx.draw.text(text, x, y, scale=1.0, color=(255,255,255,255))` | — | Queue `DrawText` |
| `ctx.draw.rect(x, y, w, h, color=(255,255,255,128))` | — | Queue `DrawRect` |
| `ctx.draw.clear()` | — | Queue `ClearDrawing` |

Draw commands persist across frames until `ctx.draw.clear()` is called. Rendered at depth 890 (between game objects and UI).

### ctx.log(message) — Debug Logging

Queues `ScriptAction::Log { message }`. Output appears in the debug console.

### Read vs Write

Read methods return values from a **snapshot** of engine state taken before event dispatch begins. Write methods queue actions applied **after** all handlers for the event finish. A script cannot read its own writes within the same event — this is intentional for deterministic dispatch.

---

## 3. Event Subscription & Decorators

### Decorator Syntax

```python
from virelai import ctx, on_event

@on_event("hotspot.interact")
def handle_door(event):
    if event.hotspot_id == "locked_door":
        if ctx.flags.get("has_key"):
            ctx.scene.go_to_room("hallway")
        else:
            ctx.draw.text("It's locked.", 400, 300, scale=2.0)

@on_event("room.enter")
def on_enter_tavern(event):
    if event.room_id == "tavern" and not ctx.flags.get("tavern_intro_played"):
        ctx.dialog.start("innkeeper", "greeting")
        ctx.flags.set("tavern_intro_played", True)
```

### Event Name Mapping

| Python event name | EngineEvent variant |
|---|---|
| `"hotspot.interact"` | `HotspotInteracted { hotspot_id }` |
| `"dialog.start"` | `DialogStarted { character_id }` |
| `"dialog.end"` | `DialogEnded { character_id }` |
| `"dialog.choice"` | `DialogChoiceSelected { choice_index }` |
| `"dialog.node"` | `DialogNodeReached { node_id, text }` |
| `"item.pickup"` | `ItemPickedUp { item_id }` |
| `"item.remove"` | `ItemRemoved { item_id }` |
| `"item.use"` | `ItemUsedOnHotspot { item_id, hotspot_id }` |
| `"flag.changed"` | `FlagChanged { key, value }` |
| `"verb.changed"` | `VerbChanged { verb }` |
| `"room.enter"` | New: `RoomEntered { room_id }` |
| `"room.exit"` | New: `RoomExited { room_id }` |
| `"asset.reloaded"` | `AssetReloaded { path, asset_type }` |

### New Events for Phase 8

Add to `EngineEvent`:
```
RoomEntered { room_id: String },
RoomExited { room_id: String },
```

Emitted by the game loop during room transitions. `RoomExited` fires before the transition, `RoomEntered` fires after the new room is set up.

### EventData

Passed to Python handlers as a simple object with attribute access. Fields match the event variant: `event.hotspot_id`, `event.room_id`, `event.item_id`, etc. Accessing a field that doesn't exist for this event type returns `None`.

### Handler Registry

`@on_event` registers the function in a `HashMap<String, Vec<HandlerEntry>>` inside the runtime.

```
struct HandlerEntry {
    script_path: String,        // source file for hot reload tracking
    handler_name: String,       // function name for debugging
    // + runtime-specific function reference (PyObject for PyO3, etc.)
}
```

### Return Value & Event Consumption

Handlers return nothing by default (`EventResult::Continue`). To consume an event (stop propagation to lower-priority handlers), return the string `"consumed"`.

### Execution Order

All Python handlers run at `EventPriority::Script` (lowest priority — after System and Plugin handlers). Within Python, handlers fire in registration order (file load order, then definition order within a file).

---

## 4. Script Loading, Hot Reload & Lifecycle

### Script Discovery

On startup, the engine scans `scripts/` directory (path from `project.toml [paths]`). Every `.py` file is loaded alphabetically. `@on_event` decorators execute during load, registering handlers.

### Hot Reload Flow

1. `FileWatcher` detects `.py` file changed
2. Engine calls `runtime.reload_script(path)`:
   - Remove all handlers registered by this script (tracked via `script_path` in `HandlerEntry`)
   - Re-execute the file (re-runs decorators, registers new handlers)
   - On failure (syntax error, import error): log error to console, keep previous handlers
3. Emit `AssetReloaded { path, asset_type: Script }`
4. Log: `"Hot reloaded: scripts/door_handler.py (3 handlers registered)"`

### New File / Deleted File

- New `.py` file in `scripts/` → loaded automatically on next watcher poll
- `.py` file deleted → all its handlers unregistered, no error

### Script State

Scripts must NOT store state in module-level variables (lost on reload). State lives in `ctx.flags` which persists across reloads and save/load. This is documented prominently in the scripting guide.

### Extended Types

Add `Script` to `ReloadedAssetType` in `virelai_core`:
```
enum ReloadedAssetType { Room, Dialog, Item, Script }
```

Add `scripts` to `PathsConfig` in `virelai_project`:
```
scripts = "scripts"    // default
```

Add `Script` to `AssetType` in `virelai_asset`:
```
enum AssetType { Room, Dialog, Item, Texture, Audio, Script }
```

**AssetCatalog signature change:** The `scan()` and `rescan()` methods currently take 6 positional directory paths. Adding `scripts_dir` as a 7th parameter is unwieldy. Instead, refactor both methods to accept a struct:

```
struct ScanDirs {
    project_root: PathBuf,
    rooms: PathBuf,
    dialogs: PathBuf,
    items: PathBuf,
    art: PathBuf,
    audio: PathBuf,
    scripts: PathBuf,
}
```

`AssetCatalog::scan(dirs: &ScanDirs)` and `rescan(&mut self, dirs: &ScanDirs)`. This is a breaking change to all call sites (`src/main.rs`, `virelai_editor_bin/src/main.rs`, `virelai check` in main.rs). The implementer must update all call sites.

---

## 5. ScriptAction Enum

```
enum ScriptAction {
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
```

### Application

Actions applied sequentially in queue order. If multiple handlers produce actions, handler 1's actions apply before handler 2's. Last write wins for conflicting actions (two `GoToRoom` calls → last room wins).

### Draw Persistence

`DrawText` and `DrawRect` are collected into a `Vec<ScriptDrawCommand>` that persists across frames until `ClearDrawing`. Rendered at depth 890 (between game objects at ~500 and UI at 900+).

### Game Loop Integration

The existing `EventBus::dispatch()` drains all queued events and runs all handlers. Phase 8 refactors this to process events one at a time, interleaving Python dispatch after each event's engine handlers.

**New method added to EventBus:**

`dispatch_iter(&mut self) -> Vec<EngineEvent>` — drains the queue and returns the events without dispatching them. The game loop then iterates:

```
let events = event_bus.dispatch_iter();
for event in &events {
    event_bus.dispatch_to_handlers(event);   // engine handlers (System, Plugin priority)
    let actions = runtime.dispatch_event(event_name, event_data);  // Python handlers (Script priority)
    for action in actions {
        apply_script_action(action, game_state);
    }
}
```

`dispatch_to_handlers(&mut self, event: &EngineEvent)` — runs all registered Rust handlers for a single event (respecting priority and consumption). This replaces the internal loop that was inside `dispatch()`.

The existing `dispatch()` method is kept for backward compatibility (calls `dispatch_iter` + `dispatch_to_handlers` internally, without Python interleaving).

---

## 6. Debug Console & Editor Integration

### Debug Console `py` Command

New command added to the debug console:

- `py <expression>` — evaluate Python expression, print result
- `py exec <statement>` — execute Python statement, apply actions

Examples:
```
> py ctx.flags.get("has_key")
True
> py exec ctx.flags.set("has_key", True)
OK
> py ctx.inventory.items()
['rusty_key', 'oil_can']
```

The console builds an `EngineContext` snapshot and calls `runtime.evaluate(code)`. For `exec`, actions are collected and applied immediately.

### Editor Scripts Tab

New bottom tab in the editor alongside Console, Assets, Animation, Dialog Graph:

- **Script list** — all `.py` files in `scripts/` directory with handler count per file
- **Handler registry** — for selected script, shows event subscriptions (e.g., "hotspot.interact → handle_door")
- **"Edit in IDE" button** — opens the script in the system's default editor (`start <path>` on Windows, `open` on macOS, `xdg-open` on Linux)

### Inspector Script Attachment

The hotspot inspector gains a "Script" field — a dropdown listing available scripts from the catalog. Selecting one sets `hotspot.script_hooks`.

### HotspotDef Extension

```
pub struct HotspotDef {
    // ... existing fields ...
    #[serde(default)]
    pub script_hooks: Option<String>,  // "scripts/door_handler.py"
}
```

Backward compatible via `#[serde(default)]`. The Hotspot runtime struct gets the same field.

---

## 7. New Crate Dependencies

```toml
# Workspace Cargo.toml additions:
virelai_script = { path = "crates/virelai_script" }

# crates/virelai_script/Cargo.toml
[dependencies]
virelai_core.workspace = true
log.workspace = true

[features]
default = ["pyo3"]
pyo3 = ["dep:pyo3"]
rustpython = ["dep:rustpython-vm"]

[dependencies.pyo3]
version = "0.23"
features = ["auto-initialize"]
optional = true

[dependencies.rustpython-vm]
version = "0.4"
optional = true
```

Root binary adds `virelai_script = { workspace = true }`.

---

## 8. File Structure

```
crates/
  virelai_script/
    Cargo.toml
    src/
      lib.rs                    # Re-exports, feature-gated runtime selection
      runtime.rs                # ScriptRuntime trait, EventData, HandlerEntry
      actions.rs                # ScriptAction enum, ScriptDrawCommand
      api.rs                    # EngineContext, FlagsAPI, InventoryAPI, etc.
      loader.rs                 # Script discovery, load order, reload lifecycle
      decorators.rs             # Handler registry (HashMap<event_name, Vec<HandlerEntry>>)
      pyo3_runtime.rs           # PyO3Runtime (feature-gated)
      rustpython_runtime.rs     # RustPythonRuntime (feature-gated)
    tests/
      actions_test.rs           # ScriptAction parsing/application tests
      api_test.rs               # EngineContext snapshot + action queue tests
      decorators_test.rs        # Handler registry tests
  virelai_core/src/
    events.rs                   # Add RoomEntered, RoomExited
  virelai_scene/src/
    room.rs                     # Add script_hooks to HotspotDef
    hotspot.rs                  # Add script_hooks to Hotspot
  virelai_asset/src/
    catalog.rs                  # Add Script to AssetType, scan scripts_dir
  virelai_project/src/
    config.rs                   # Add scripts path to PathsConfig
    context.rs                  # Add scripts_dir() accessor
  virelai_debug/src/
    commands.rs                 # Add "py" and "py exec" commands
  virelai_editor/src/
    panels/scripts_tab.rs       # New: Scripts editor tab
    panels/inspector.rs         # Add script_hooks field for hotspots
    state.rs                    # Add scripts tab state
  virelai_editor_bin/src/
    main.rs                     # Wire up Scripts tab
test_project/
  scripts/
    example.py                  # Example script demonstrating API
src/
  main.rs                       # Script runtime init, event dispatch, action application
```

---

## 9. Error Handling

| Failure | Response |
|---------|----------|
| Script file syntax error on load | Log error, skip script, engine continues |
| Import error | Log error, skip script |
| Uncaught exception in handler | Catch at FFI boundary, discard pending actions, log traceback, other handlers continue |
| Hot reload syntax error | Reject reload, keep previous handlers, log error |
| PyO3 initialization failure | Log error, scripting disabled for session |
| RustPython initialization failure | Log error, scripting disabled for session |
| `py` console command error | Print error to console output, no crash |
| Script calls unknown API method | Python AttributeError, caught normally |

---

## 10. Testing Strategy

**Unit tests (virelai_script crate):**

`actions_test.rs`:
- ScriptAction enum construction
- Action queue ordering

`api_test.rs`:
- EngineContext snapshot captures correct state
- Write methods queue correct ScriptAction variants
- Read methods return snapshot values (not affected by queued writes)

`decorators_test.rs`:
- Register handler for event
- Multiple handlers for same event
- Remove handlers by script path (reload)
- Handler count per script

**Integration tests (require Python — may need CI configuration):**
- Load a test `.py` script with `@on_event` decorator
- Dispatch event → handlers fire → actions returned
- Reload script → old handlers removed, new ones registered
- Syntax error in script → graceful handling
- `evaluate()` returns expression result

**Manual testing:**
- Write a script that sets a flag on room enter → flag visible in debug console
- Edit script while game running → hot reload picks it up
- `py ctx.flags.get("test")` in debug console → returns correct value
- Editor Scripts tab shows loaded scripts and handlers
- Attach script to hotspot in editor → script_hooks saved in RON

---

## 11. Example Script

```python
# scripts/tavern_logic.py
from virelai import ctx, on_event

@on_event("room.enter")
def on_enter_tavern(event):
    """Play innkeeper greeting on first tavern visit."""
    if event.room_id == "tavern" and not ctx.flags.get("tavern_visited"):
        ctx.dialog.start("innkeeper", "greeting")
        ctx.flags.set("tavern_visited", True)
        ctx.log("Tavern intro triggered")

@on_event("hotspot.interact")
def on_locked_chest(event):
    """Handle the locked chest interaction."""
    if event.hotspot_id == "locked_chest":
        if ctx.inventory.has("rusty_key"):
            ctx.flags.set("chest_opened", True)
            ctx.inventory.remove("rusty_key")
            ctx.draw.text("The chest creaks open!", 400, 300, scale=2.0)
        else:
            ctx.draw.text("It's locked. You need a key.", 400, 300, scale=2.0)

@on_event("item.pickup")
def on_key_pickup(event):
    """Show hint when key is picked up."""
    if event.item_id == "rusty_key":
        ctx.draw.text("This might open something...", 400, 350, scale=1.5, color=(200, 200, 100, 255))
```
