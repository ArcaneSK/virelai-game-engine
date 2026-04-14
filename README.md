<p align="center">
  <img src="assets/branding/virelai-logo.png" alt="Virelai Engine" width="256">
</p>

<h1 align="center">Virelai Engine</h1>

<p align="center">
  A modern 2D adventure game engine built in Rust, inspired by classic point-and-click adventure games. Virelai blends traditional authored storytelling with AI-powered dialog, letting characters respond dynamically while staying in character.
</p>

---

## Quick Start

```bash
# Build everything
cargo build --workspace

# Run the game (with a project)
cargo run -- run --project test_project/project.toml

# Run the game (without a project, uses test data fallback)
cargo run

# Run the scene editor
cargo run -p virelai_editor_bin

# Validate a project
cargo run -- check --project test_project/project.toml

# Validate locale translation coverage
cargo run -- check --project test_project/project.toml --locale fr

# Run all tests
cargo test --workspace
```

## Architecture

Virelai is organized as a Cargo workspace with 17 crates:

| Crate | Purpose |
|-------|---------|
| `virelai_core` | Shared types (Vector2, Color, Rect), event bus, FlagStore, error types |
| `virelai_render` | 2D wgpu renderer, camera, sprite pipeline, bitmap font, TextBox |
| `virelai_input` | Keyboard and mouse input state, action mapping |
| `virelai_anim` | Sprite sheets, animation frames, animation state machine |
| `virelai_scene` | Rooms (RON), hotspots, walk areas, A* pathfinding, scene manager |
| `virelai_audio` | Music playback via kira |
| `virelai_dialog` | Dialog trees (TOML), choice branching, AI profiles |
| `virelai_inventory` | Item definitions (TOML), registry, combinations, use-on |
| `virelai_project` | Project config (project.toml), player settings, save/load, string tables |
| `virelai_asset` | Asset catalog, file watcher, hot reload, validation, .vpak archives |
| `virelai_ai` | AI dialog generation via HTTP API (OpenAI-compatible) |
| `virelai_debug` | Debug overlay, console with 16 commands, perf stats |
| `virelai_script` | Python scripting via PyO3 (event handlers, engine API, hot reload) |
| `virelai_plugin` | Plugin discovery, manifest parsing, dependency resolution, registry |
| `virelai_editor` | Scene editor logic (state, undo/redo, panels, I/O) |
| `virelai_voice` | Voice synthesis: TTS backends (Kokoro local, HTTP API), viseme timing |
| `virelai_editor_bin` | Standalone editor application (egui + wgpu) |

## Creating a New Project

```bash
virelai new my-adventure
```

Creates a complete project directory with:
- `project.toml` — project configuration
- `data/rooms/start.ron` — starter room with walk area
- `locales/en.toml` — starter string table
- Standard directories: art/, audio/, dialogs/, scripts/, plugins/, saves/

## CLI Commands

```bash
# Create a new project
virelai new <name>

# Run the game
virelai run [--project <path>] [--release]

# Validate project references
virelai check [--project <path>]

# Validate locale translation coverage
virelai check --locale fr [--project <path>]

# Build a distributable package
virelai build --target windows [--project <path>] [--release]

# Pack a .vpak archive
virelai pack [--project <path>]

# Open the scene editor (separate binary)
cargo run -p virelai_editor_bin
# Or after installation:
virelai editor
```

If no `--project` flag is given, the engine searches for `project.toml` in the current directory and walks up parent directories (like git finding `.git`).

If no `project.toml` is found anywhere, the engine falls back to the `test_rooms/` and `test_data/` directories.

## Project Structure

A Virelai game project looks like:

```
my-game/
  project.toml              # Project configuration
  data/
    rooms/
      tavern.ron            # Room definitions (RON format)
      street.ron
    items/
      rusty_key.toml        # Item definitions (TOML format)
      oil_can.toml
  dialogs/
    innkeeper.toml          # Dialog trees (TOML format)
  scripts/
    example.py              # Python scripts (auto-loaded)
  art/                      # Textures (.png)
  audio/                    # Music/SFX (.ogg)
  locales/                  # String tables for localization
    en.toml                 # Default locale (English)
    fr.toml                 # French translation
  plugins/                  # Optional plugin packages
    my_plugin/
      plugin.toml           # Plugin manifest
      scripts/              # Plugin Python scripts
      data/                 # Plugin rooms, dialogs, items
      assets/               # Plugin art and audio
  saves/                    # Save files (auto-created)
    settings.toml           # Player settings (auto-created)
  build/                    # Output directory (virelai build)
    windows/
```

### project.toml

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
scripts = "scripts"
saves = "saves"

[ai]
enabled = false
base_url = "https://api.openai.com/v1"
model = "gpt-4-turbo"
api_key_env = "OPENAI_API_KEY"
timeout_secs = 5
max_tokens = 200

[menu_theme]
# Optional: customize options menu appearance
# bg_color = [0.0, 0.0, 0.0, 0.8]
# font_scale = 2.5

[[custom_settings]]
id = "text_speed"
name = "Text Speed"
type = "slider"
min = 1
max = 10
default = "5"

[build]
compress_saves = false
```

## Data Formats

### Room Definitions (RON)

```ron
(
    id: "tavern",
    background_color: (0.25, 0.15, 0.1, 1.0),
    layers: [],
    walk_areas: [
        (id: "floor", polygon: [(80.0, 400.0), (1200.0, 400.0), (1200.0, 680.0), (80.0, 680.0)]),
    ],
    walkbehinds: [],
    hotspots: [
        (
            id: "barrel",
            name: "Old Barrel",
            region: (200.0, 340.0, 80.0, 60.0),
            walk_to: Some((240.0, 420.0)),
            actions: {"look": "A dusty old barrel.", "interact": "It won't budge."},
            dialog_ref: None,
            pickup_item: None,
            visible_when: [],
            interactable_when: [],
        ),
    ],
    exits: [
        (id: "to_street", target_room: "street", region: (1180.0, 400.0, 40.0, 280.0), transition: "fade"),
    ],
    music: None,
)
```

### Dialog Trees (TOML)

```toml
[meta]
character_id = "innkeeper"
portrait = "innkeeper_portrait.png"

[ai_profile]
personality = "Grizzled innkeeper, seen much, speaks plainly"
speech_style = "Direct, occasional dialect"
knowledge = ["local legends", "ship routes"]
secrets = ["knows where the treasure is hidden"]

[[nodes]]
id = "greeting"
type = "say"
text = "Welcome to the tavern, stranger!"
next = "greeting_choices"

[[nodes]]
id = "greeting_choices"
type = "choice"
text = "What'll it be?"
choices = [
    { text = "Tell me about the ship", next = "ship_talk" },
    { text = "I need a room", next = "room_talk", requires = ["has_coin"] },
    { text = "Goodbye", next = "goodbye" },
]

[[nodes]]
id = "ship_ai"
type = "ai"
enabled = true
fallback = "Aye, the seas are treacherous these days."
constraints = "Keep under 100 words. Stay in character."
next = "greeting_choices"
```

### Item Definitions (TOML)

```toml
[item]
id = "rusty_key"
name = "Rusty Key"
description = "An old, rusty key. Wonder what it opens?"
icon = "rusty_key.png"

[[combinations]]
with = "oil_can"
result = "oiled_key"
text = "You oil the rusty key. It looks much better now."

[[use_on]]
hotspot = "locked_chest"
text = "You unlock the chest with the key!"
sets = ["chest_opened"]
removes_item = true
```

## In-Game Controls

### Gameplay

| Key/Action | Function |
|-----------|----------|
| Left-click | Apply current verb to hotspot, or walk to point |
| Right-click | Open verb coin (radial menu) |
| Tab | Toggle inventory panel |
| Escape | Open options menu |
| F5 | Quick save (slot 0) |
| F9 | Quick load (slot 0) |

### Verb System

Four verbs: **Look**, **Take**, **Use**, **Talk**. Set via:
- **Verb bar** at bottom of screen (click buttons)
- **Verb coin** (right-click anywhere)

With an item selected from inventory, left-clicking a hotspot uses that item on it.

### Debug Overlay

| Key | Function |
|-----|----------|
| ` (Backquote) | Cycle: off -> overlay on -> console open -> off |

**Console commands:**
- `help` -- list commands
- `flags` / `flag set <name> <bool>` / `flag get <name>` -- inspect/modify flags
- `inventory` / `item add <id>` / `item remove <id>` -- inspect/modify inventory
- `teleport <x> <y>` -- move player
- `room` / `room goto <id>` -- inspect/change room
- `hotspots` -- list current room hotspots
- `stats` -- performance stats
- `reload` -- force hot reload
- `save <slot>` / `load <slot>` -- save/load game
- `overlay <type>` -- toggle overlay layer (hotspots/walkgrid/walkareas/exits/perf/player)
- `py <expr>` -- evaluate a Python expression and print the result
- `py exec <code>` -- execute Python code (mutations are applied to game state)
- `clear` -- clear console output

### Options Menu

Opened with Escape. Tabs:
- **Display** -- resolution, fullscreen
- **Audio** -- music volume, SFX volume
- **Custom** -- game-specific settings defined in project.toml

## Scene Editor

Launch: `cargo run -p virelai_editor_bin`

On startup, the editor shows the **Welcome screen** — no `--project` argument is required. From there you can:
- **New Project** — type a project name and click Create to scaffold a new project
- **Recent Projects** — click any previously opened project to reopen it
- **Open Other** — opens a native file dialog to browse for a `project.toml`

Once a project is open, the start room is loaded automatically and the window title reflects the current state: `Virelai Editor — ProjectName — room.ron *` (the `*` indicates unsaved changes).

### Asset Browser

The Asset Browser (bottom tab) provides full folder navigation:
- **Folder tree** — browse the project directory hierarchy
- **OS file drop** — drag files from Explorer into the editor to import them into the correct subfolder automatically
- **Internal drag-and-drop** — drag an asset from the browser to an inspector field to assign it

### Layout

- **Left panel** -- Scene tree: collapsible view of room entities
- **Center** -- Viewport: room preview with colored overlays
- **Right panel** -- Inspector: property editor for selected entity
- **Bottom** -- Tabs: Console, Asset Browser, Animation Preview, Dialog Graph

### Editor Controls

| Action | Function |
|--------|----------|
| Left-click | Select entity / place entity (depending on mode) |
| Left-drag | Move selected entity / draw rect (hotspot/exit mode) |
| Right-click | Context menu (delete, duplicate) / close polygon (walk area mode) |
| Middle-drag | Pan viewport |
| Scroll wheel | Zoom viewport |
| Ctrl+S | Save room |
| Ctrl+Z | Undo |
| Ctrl+Y | Redo |
| Delete | Delete selected entity |
| Escape | Cancel current drawing / switch to Select mode |

### Edit Modes (toolbar)

- **Select** -- click to select, drag to move
- **Hotspot** -- drag to draw rectangle
- **Walk Area** -- click vertices, right-click to close polygon
- **Exit** -- drag to draw rectangle
- **Walkbehind** -- click to place

### Play Button

Click the play button in the menu bar to launch the game with `virelai run`. The editor stays open -- save changes and the running game hot-reloads them.

## AI Dialog

Virelai supports AI-generated dialog responses via any OpenAI-compatible API (OpenAI, Anthropic, llama.cpp server, Ollama).

### Setup

1. Set the `[ai]` section in `project.toml`
2. Set your API key as an environment variable:
   ```bash
   export OPENAI_API_KEY=sk-...
   ```
3. Mark dialog nodes as `type = "ai"` with `fallback` text

### Using with llama.cpp (local, offline)

```bash
# Start llama.cpp server
./llama-server --model path/to/model.gguf --port 8080

# Configure project.toml
[ai]
enabled = true
base_url = "http://localhost:8080/v1"
model = "local"
api_key_env = ""
```

### Fallback Behavior

If AI generation fails (network error, timeout, constraint violation), the engine displays the node's `fallback` text. The game always works without AI -- every AI node has scripted fallback content.

## Python Scripting

Virelai supports Python scripting for game logic via PyO3 (CPython FFI). Scripts live in the project's `scripts/` directory and are loaded automatically at startup.

### Writing Scripts

Create `.py` files in your project's `scripts/` directory (configured via `[paths]` in project.toml):

```python
from virelai import ctx, on_event

@on_event("room.enter")
def on_enter_tavern(event):
    if event["room_id"] == "tavern":
        ctx.log("Player entered the tavern!")
        if not ctx.flags.get("tavern_visited"):
            ctx.flags.set("tavern_visited", True)
            ctx.dialog.start("innkeeper", "greeting")

@on_event("hotspot.interact")
def on_barrel_interact(event):
    if event["hotspot_id"] == "barrel" and not ctx.flags.get("found_key"):
        ctx.flags.set("found_key", True)
        ctx.inventory.add("rusty_key")
        ctx.log("Found a rusty key in the barrel!")
```

### The @on_event Decorator

Register handlers for engine events:

| Event | Fields |
|-------|--------|
| `room.enter` | `room_id` |
| `room.exit` | `room_id` |
| `hotspot.interact` | `hotspot_id` |
| `dialog.start` | `character_id` |
| `dialog.end` | `character_id` |
| `dialog.choice` | `choice_index` |
| `dialog.node` | `node_id`, `text` |
| `item.pickup` | `item_id` |
| `item.remove` | `item_id` |
| `item.use` | `item_id`, `hotspot_id` |
| `flag.changed` | `key`, `value` |
| `verb.changed` | `verb` |

### Available ctx APIs

| API | Methods |
|-----|---------|
| `ctx.flags` | `get(name)`, `set(name, value)`, `all()` |
| `ctx.inventory` | `has(item_id)`, `items()`, `add(item_id)`, `remove(item_id)` |
| `ctx.dialog` | `active()`, `node_id()`, `node_text()`, `start(character_id, start_node)` |
| `ctx.scene` | `current_room()`, `hotspots()`, `hotspot_name(id)`, `go_to_room(room_id)` |
| `ctx.camera` | `position()`, `set_position(x, y)`, `set_follow_speed(speed)` |
| `ctx.audio` | `play_music(path)`, `stop_music()` |
| `ctx.animation` | `state()`, `set_state(state_name)` |
| `ctx.player` | `position()`, `set_position(x, y)`, `walk_to(x, y)` |
| `ctx.draw` | `text(text, x, y, ...)`, `rect(x, y, w, h, ...)`, `clear()` |
| `ctx.log(msg)` | Log a message to the engine console |

Read operations return current engine state. Write operations (set, add, remove, start, go_to_room, etc.) are queued as actions and applied by the game loop after all handlers for an event have run.

### Debug Console

Use the `py` command in the debug console (open with backtick key):

```
> py ctx.flags.all()
{'tavern_visited': True, 'found_key': False}

> py exec ctx.flags.set("found_key", True)
OK

> py exec ctx.inventory.add("rusty_key")
OK
```

## Plugin System

Plugins are self-contained packages that extend the game with additional scripts, data, and assets. Drop a plugin folder into the project's `plugins/` directory and it is loaded automatically at startup.

### Plugin Directory Structure

```
plugins/
  my_plugin/
    plugin.toml         # Required manifest
    scripts/            # Python scripts (merged into script runtime)
    data/
      rooms/            # Additional rooms
      dialogs/          # Additional dialog trees
      items/            # Additional item definitions
    assets/             # Textures and audio
```

### Plugin Manifest (plugin.toml)

```toml
[plugin]
name = "my_plugin"
version = "1.0.0"
description = "Adds a hidden dungeon area"
engine_version = "0.1.x"   # "x" means any patch version

[provides]
scripts = ["scripts/dungeon.py"]
```

### How Plugins Work

- **Scripts** from plugins are merged into the script runtime alongside project scripts.
- **Data** (rooms, dialogs, items) is merged into the asset catalog and available by ID.
- **Assets** (textures, audio) are merged into the asset catalog.
- Plugins are loaded after the project's own assets, so projects can override plugin data by using the same ID.
- The engine fires `PluginLoaded` / `PluginError` events for each plugin.

### Dependency Resolution

Plugins can declare dependencies on other plugins. The registry performs topological ordering so dependencies are loaded first. Circular dependencies are reported as errors at startup.

---

## Build & Distribution

Use the CLI to create distributable builds and packed archives.

### Building for a Target

```bash
virelai build --target windows [--project <path>] [--release]
```

Output is placed in `build/windows/` under the project root. The build step:
1. Copies the engine binary.
2. Packs all project assets into `game.vpak` (zstd-compressed archive).
3. Writes a manifest listing all included assets.

Currently supported targets: `windows`. Additional targets (Linux, macOS) are planned.

### Packing a .vpak Archive

```bash
virelai pack [--project <path>]
```

Creates a `.vpak` file containing all project assets. The format:
- **Manifest** -- a JSON index of every entry (name, offset, size, compression flag).
- **Entries** -- file data concatenated after the manifest, each optionally compressed with zstd.
- **Extension** -- `.vpak` (Virelai Package).

The engine checks for `game.vpak` next to its binary at startup. If found, it reads assets from the archive instead of the filesystem, enabling single-file distribution.

---

## Voice & TTS

Virelai supports voice synthesis for dialog via local Kokoro TTS or cloud API backends. Characters can have per-character voice profiles, and individual dialog nodes can reference pre-recorded audio files.

### CLI Commands

```bash
virelai voice setup --project path/to/project.toml   # Check TTS configuration
virelai voice list --project path/to/project.toml     # List available voices
virelai voice test --project path/to/project.toml     # Test TTS with a sample phrase
```

### Voice Profiles in Dialog TOML

Each dialog file can include a `[voice_profile]` section to configure TTS for that character:

```toml
[voice_profile]
voice_id = "alloy"    # TTS voice name (e.g. "alloy", "echo", "nova")
pitch = 0.0           # Pitch adjustment in semitones (0 = default)
speed = 1.0           # Speed multiplier (1.0 = normal)
```

Individual nodes can also reference pre-recorded audio files:

```toml
[[nodes]]
id = "greeting"
type = "say"
text = "Welcome, traveler!"
voice_file = "innkeeper_greeting.ogg"   # Plays instead of TTS
```

### TTS Backends

- **Local Kokoro TTS** -- Uses a local ONNX model for offline synthesis. Enable with the `kokoro` feature flag and configure a model path in `project.toml`.
- **HTTP API** -- OpenAI or ElevenLabs compatible TTS APIs. Configure in `[voice.api_tts]` with `base_url`, `api_key_env`, and `model`.
- **Fallback chain** -- If the primary backend fails, the engine tries the fallback backend before falling back to text-only display.

### Project Configuration

```toml
[voice]
enabled = true

[voice.api_tts]
base_url = "https://api.openai.com/v1"
api_key_env = "OPENAI_API_KEY"
model = "tts-1"

[voice.kokoro]
model_path = "models/kokoro-v0_19.onnx"
```

### Voice Volume

The options menu Audio tab includes a Voice Volume slider alongside Music and SFX volume. Voice volume is persisted in player settings.

---

## Localization

Virelai supports multiple languages through string tables and opt-in dialog text keys.

### String Tables

Store translations in `locales/<locale>.toml`. Nested TOML tables are flattened to dotted keys:

```toml
# locales/en.toml  (default locale)
[dialog.innkeeper]
greeting = "Welcome to the tavern, stranger!"
farewell = "Safe travels!"

[ui]
inventory = "Inventory"
save = "Save"
```

```toml
# locales/fr.toml
[dialog.innkeeper]
greeting = "Bienvenue à la taverne, étranger !"
farewell = "Bon voyage !"

[ui]
inventory = "Inventaire"
save = "Sauvegarder"
```

Configure supported locales in `project.toml`:

```toml
[localization]
default_locale = "en"
supported_locales = ["en", "fr", "de"]
```

### Using Text Keys in Dialogs

Add a `text_key` to dialog nodes to use the string table instead of inline text:

```toml
[[nodes]]
id = "greeting"
type = "say"
text_key = "dialog.innkeeper.greeting"
text = "Welcome to the tavern, stranger!"   # fallback if key not found
next = "greeting_choices"
```

The engine looks up `text_key` in the active string table first. If not found, it falls back to the inline `text` field.

### Language Selection

The active language is stored in `saves/settings.toml`. In the options menu (Escape key), a **Language** row appears in the Display tab whenever more than one locale is configured. Click it to cycle through available languages.

### Validating Translations

```bash
virelai check --locale fr [--project <path>]
```

Example output:
```
Locale check: fr vs en (default)
Keys in en: 12
Keys in fr: 10

Missing in fr (2):
  dialog.innkeeper.ship_talk
  ui.settings

Orphaned in fr (0):
  (none)

Coverage: 83.3% (10/12)
Result: 2 missing translations
```

Exits with code 1 if any translations are missing, suitable for CI.

---

## Hot Reload

While the game is running, editing and saving data files triggers automatic reload:
- `.ron` room files -- room reloaded, walk grid rebuilt
- `.toml` dialog files -- dialog tree reloaded
- `.toml` item files -- item definitions reloaded
- `.py` script files -- script reloaded, handlers re-registered

Debounce: 200ms (multiple rapid saves coalesce into one reload).

## Save System

- **Quick save/load** -- F5/F9 (slot 0)
- **Auto-save** -- on room transitions (slot 99)
- **Format** -- RON (human-readable in dev, zstd-compressed with `--release`)

Save files stored in `<project>/saves/`.

## Building

```bash
# Development build
cargo build --workspace

# Release build
cargo build --workspace --release

# Run tests
cargo test --workspace

# Run linter
cargo clippy --workspace -- -D warnings
```

## Technology Stack

| Component | Technology |
|-----------|-----------|
| Language | Rust 2021 |
| Rendering | wgpu (Vulkan/DX12/Metal/WebGPU) |
| Windowing | winit |
| Audio | kira |
| Editor UI | egui |
| Serialization | RON (rooms), TOML (dialogs, items, config, locales, plugins) |
| AI | reqwest (HTTP client for OpenAI-compatible APIs) |
| Scripting | PyO3 (CPython FFI) |
| CLI | clap |
| File watching | notify |
| Save compression | zstd |
| Distribution | .vpak (zstd-compressed asset archives) |
