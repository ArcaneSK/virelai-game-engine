# Virelai Engine — Design Specification

**Date:** 2026-03-27
**Status:** Draft
**Author:** Human + Claude

## Overview

Virelai is a modern 2D adventure game engine built in Rust, designed for creating classic point-and-click adventure games in the style of LucasArts and Sierra (Curse of Monkey Island, King's Quest). It features high-detail hand-painted environments, multi-layer depth systems, AI-powered dialog, and cross-platform compilation.

Named after the medieval French poetic form, Virelai prioritizes narrative craftsmanship, modularity, and modern tooling while honoring the classic adventure game tradition.

### Goals

- Build a modern, performant 2D adventure game engine in Rust
- Support classic point-and-click gameplay with modern enhancements
- Provide AI-powered dialog that blends seamlessly with authored content
- Enable cross-platform builds (Windows, Web, Mobile) from a single project
- Offer a modular, extensible architecture with Python scripting and native plugins
- Include visual dev tools (scene editor) and runtime debug overlay
- Be clean enough for open-source release on GitHub

### Target Audience

Primary: personal tinkering and game development. Secondary: open-source release for other adventure game developers.

---

## Technology Stack

| Layer | Technology | Purpose |
|-------|-----------|---------|
| Language | Rust | Core engine, safety, performance |
| GPU | wgpu | Cross-platform rendering (Vulkan, Metal, DX12, WebGPU) |
| Windowing | winit | Cross-platform window/input management |
| Audio | kira | Music, SFX, voice playback, spatial audio |
| Gamepad | gilrs | Controller input across platforms |
| Editor UI | egui | Immediate-mode GUI for editor and debug overlay |
| Python | PyO3 | Rust-Python bridge for scripting layer |
| Serialization | RON / TOML | Human-readable data formats for game content |
| Asset DB | SQLite | Asset tracking manifest |
| Build/WASM | wasm-pack / trunk | Web target compilation |

---

## Architecture

### Crate Structure

Virelai is organized as a Cargo workspace with each module as an independent crate:

| Crate | Responsibility |
|-------|---------------|
| `virelai_core` | Shared types (Vector2, Color, Rect, EntityId), event definitions, trait interfaces, error types |
| `virelai_render` | 2D renderer, layer system, parallax, walkbehinds, 2.5D effects, camera |
| `virelai_scene` | Scene graph, rooms, hotspots, walk areas, transitions, z-ordering |
| `virelai_anim` | Sprite sheets, skeletal animation, walk cycles, animation state machines |
| `virelai_dialog` | Data-driven dialog (trees, parser, barks), text + audio sync, conditions |
| `virelai_inventory` | Items, combinations, use-on interactions, inspection UI |
| `virelai_input` | Mouse, keyboard, controller, touch, configurable action mapping |
| `virelai_audio` | Music, SFX, voice, spatial audio, crossfade, ducking |
| `virelai_asset` | Asset pipeline, hot reload, format loading, packing, tracking |
| `virelai_project` | Project files, multi-project management, config, save system |
| `virelai_ai` | AI dialog backend, smart prompting, guardrails, blend engine |
| `virelai_editor` | Scene editor, hotspot placement, walk area editing, asset browser |
| `virelai_debug` | In-engine overlay, console, visualization, performance stats |

### Communication Pattern — Event Bus

Modules communicate via a typed event bus defined in `virelai_core`. Key design decisions:

- **Dispatch model:** Synchronous within the game loop's update phase. Events are queued during a frame and dispatched in order at a defined point in the update cycle. This ensures deterministic behavior for saves and replays.
- **Threading:** Single-threaded dispatch on the main game thread. Background work (AI generation, asset loading) communicates results back via events posted to the queue.
- **Event lifecycle:** Emit → Filter (conditions check) → Dispatch (ordered by priority) → Handle. Handlers execute in registration order within a priority level.
- **Consumption:** Handlers can mark an event as consumed, preventing lower-priority handlers from seeing it. This enables override patterns in plugins.
- **Priority levels:** System (engine internals, highest) → Plugin → Script (Python handlers, lowest). Within a level, dispatch follows registration order.
- **Performance:** Events are typed Rust enums with zero-cost matching. High-frequency events (render, input polling) bypass the bus and use direct function calls.

Standard events include: `room.enter`, `room.exit`, `hotspot.interact`, `item.pickup`, `item.combine`, `dialog.start`, `dialog.choice`, `flag.changed`, `plugin.loaded`, etc. Python scripts subscribe via decorators (`@on_event`).

---

## Rendering & Depth System

### Layer Stack (back to front)

1. **Parallax far layers** (sky, distant scenery) — scroll factor 0.05x–0.2x
2. **Parallax mid layers** (trees, buildings) — scroll factor 0.3x–0.5x
3. **Main background** — hand-painted room art at 1.0x scroll
4. **Walk area** — invisible polygon for pathfinding (editor-only visualization)
5. **Walkbehind regions** — depth masks where characters occlude behind objects
6. **Character & object layer** — Y-sorted sprites and skeletal animations
7. **Foreground overlay** — always-in-front elements (table edges, foliage), can scroll >1.0x
8. **UI layer** — inventory bar, dialog box, cursor, verb coin (screen-space fixed)

### Three Depth Mechanisms

**1. Parallax Scrolling**
Each layer has a configurable `scroll_factor`. Camera pans cause layers to move at different speeds, creating depth illusion. Foreground layers can scroll faster than the camera for extra immersion.

**2. Walkbehind Depth**
Two approaches, configurable per scene:
- **Baseline method** (classic AGS approach): Character's foot Y-position compared against a baseline Y — if below, render character behind the mask region.
- **Depth map method** (modern): Per-pixel depth buffer for smoother partial occlusion. Allows gradual reveals as character moves.

**3. 2.5D Effects**
Optional per-scene GPU shader effects:
- **Perspective scaling:** Character shrinks walking "away," grows walking "toward"
- **Dynamic lighting:** Normal maps on 2D art with point/directional light sources casting shadows
- **Mouse-reactive parallax shift:** Subtle layer offset based on cursor position for a sense of perspective

### Camera System

| Mode | Description |
|------|-------------|
| Follow | Tracks player with configurable smoothing, dead zones, and look-ahead |
| Fixed | Locked camera for single-screen rooms. Pan between fixed positions on triggers |
| Cinematic | Scripted camera moves — zoom, pan, shake, focus on object. For cutscenes |
| Transitions | Fade, dissolve, wipe, iris, custom shader transitions between scenes |

### wgpu Render Pipeline

1. Sort layers by z-depth
2. Apply parallax offsets
3. Render background layers
4. Y-sort characters & objects
5. Apply walkbehind masks
6. Render foreground layers
7. 2.5D shader effects
8. Post-processing
9. UI overlay

All rendering via wgpu render passes. Sprite batching for performance. Texture atlasing for characters. Large background images streamed/tiled for memory efficiency.

**WebGPU vs WebGL2 Feature Matrix:**
The depth map walkbehind method and dynamic lighting (normal maps) use fragment shaders, which work on both WebGPU and WebGL2. The following features require WebGPU and degrade gracefully on WebGL2:
- Custom post-processing chains → limited to a single configurable post-process pass on WebGL2
- Compute-based particle effects (future) → disabled on WebGL2

The core rendering pipeline (layers, parallax, sprite batching, baseline walkbehinds, perspective scaling) works identically on both backends.

### Performance Targets

| Metric | Desktop | Web | Mobile |
|--------|---------|-----|--------|
| Frame rate | 60 FPS | 60 FPS | 60 FPS (30 FPS fallback) |
| Draw calls | < 100 per frame | < 100 per frame | < 80 per frame |
| Texture memory | < 512 MB | < 256 MB | < 128 MB |
| Background load | < 50ms | < 100ms | < 100ms |

---

## Scene & Interaction System

### Room Definition

Each room is a RON data file containing:
- Background and layer image references with z-depth and scroll factors
- Walk area polygon reference
- Walkbehind mask references with baselines
- Hotspot definitions (region, cursor, walk-to point, per-verb actions, conditions)
- NPC placements (position, facing, sprite, dialog reference, idle animation)
- Exit regions (target room, transition type)
- Music/ambient audio reference
- Attached Python script references

### Interaction Model (Configurable per project)

| Style | Description |
|-------|-------------|
| Verb Coin | Right-click opens radial menu: Look, Use, Talk. Context-sensitive per hotspot (Curse of Monkey Island) |
| Verb Bar | Bottom panel with verbs: Give, Open, Close, Pick Up, Look At, Talk To, Push, Pull, Use (Monkey Island 1 & 2) |
| Single Click | Left-click = interact (context-sensitive), right-click = examine. Modern simplified style |
| Custom | Define verbs, input bindings, and UI layout via config + Python scripting |

Selected in `project.toml` via `interaction.style`.

### Hotspot System

Each hotspot defines:
- `id`, `name` — unique identifier and display name
- `region` — bounding rectangle or polygon
- `cursor` — cursor type when hovering
- `walk_to` — point + facing direction where character walks before interaction
- `actions` — map of verb → action (inline text, script reference, or dialog trigger)
- `use_with` — map of inventory item → action for item-on-hotspot combinations
- `conditions` — visibility/interactability tied to game flags

### Pathfinding & Walking

- **Walk areas:** Polygonal regions defining walkable space. Multiple per room, enable/disable via flags.
- **Pathfinding:** A* on nav mesh generated from walk area polygons. Handles obstacles and dynamic obstacles (NPCs). Catmull-Rom spline interpolation for smooth paths.
- **Scaling zones:** Regions within walk areas that scale character based on Y position. Configurable min/max scale.
- **Walk animation:** 8-direction walk cycles (or 4 + horizontal flip). Auto-direction selection based on path tangent. States: idle, walk, run, custom (via animation state machine).
- **Walk-to points:** Each hotspot defines where the character walks before interacting, including facing direction.
- **Scene events:** `on_enter`, `on_exit`, `on_idle`, `on_first_visit`. Region triggers. Timer events. All hookable from Python.

---

## Dialog System

### Node Types

| Type | Description |
|------|-------------|
| **Say** | Fixed text line with optional voice audio. Supports text effects (typewriter, emphasis) |
| **Choice** | Player picks from options. Conditional visibility (flags, inventory). "Already said" dimming |
| **AI** | LLM-generated response with constraints, fallback text, character profile context |
| **Anchor** | Plot-critical scripted line. Never skipped or AI-replaced. Sets flags, triggers events |
| **Bark** | Ambient NPC chatter. Timer or trigger based. Floats above character head |
| **Branch** | Conditional routing. Checks flags, inventory, relationships, random chance |
| **Script** | Calls Python function mid-dialog. Can play animations, move camera, give items |
| **Narration** | No speaker. Descriptive text overlay for inner monologue, scene descriptions |

### Dialog Data Format

Dialogs are defined in TOML files per character. Each file contains:
- `[meta]` — character ID, portrait art, voice file directory
- `[ai_profile]` — personality description, speech style, knowledge list, secrets (things the character must not reveal)
- `[[nodes]]` — array of dialog nodes with: `id`, `text`, `voice`, `choices`, `ai` flag, `constraints`, `fallback`, `next`, `anchor` flag, `sets` (flags to set), `unlocks` (exits/features to enable)

### AI Dialog Integration

`virelai_ai` is a core crate, feature-gated (compiled in by default, toggled on/off at project, scene, character, or dialog node level).

**Smart Prompting Pipeline:**
1. **Trigger** — dialog node marked `ai: true`
2. **Context Assembly** — automatic injection of: character profile, current mood/relationship, story state flags, conversation history, narrative constraints
3. **Generation** — LLM produces response within guardrails
4. **Validation** — output checked against constraints, filtered for spoilers, scored for quality
5. **Delivery** — seamlessly into dialog UI, indistinguishable from scripted text. Falls back to authored `fallback` text on failure.

**Backends (pluggable):**
- Local models: llama.cpp, ONNX runtime (for offline desktop play)
- API-based: OpenAI, Anthropic, custom endpoints
- Configurable per project in `project.toml`

**Platform-Specific AI Strategy:**

| Platform | Strategy | Notes |
|----------|----------|-------|
| Desktop (Windows) | Local models or API | llama.cpp with quantized models (7B Q4). Target: <2s response latency |
| Web | API-only | No local model support in WASM. AI requires internet connection. Scripted fallback for offline |
| Mobile | API preferred, small local models optional | Quantized 1-3B models via ONNX if local. Target: <3s response. Battery/thermal considerations |

**Response latency target:** AI dialog responses must arrive within 2 seconds on desktop, 3 seconds on mobile. If exceeded, the engine displays a brief thinking animation and falls back to scripted text after a configurable timeout (default 5s).

**Model distribution:** Local models are NOT bundled with the game. They are downloaded separately via `virelai ai setup` CLI command, or the game prompts on first run. Model files stored in `~/.virelai/models/`.

**Granularity:** Enable/disable per project → per scene → per character → per dialog node. A single conversation can mix scripted anchors and AI-generated responses.

### Audio Pipeline

- Per-node voice file references with text-audio synchronization
- Lip-sync support (Rhubarb format)
- TTS fallback for AI-generated nodes without pre-recorded audio (local or API, configurable per character voice profile)
- **Per-character voice profiles:** Each NPC has a unique voice identity. Voice selection is configurable per character in dialog TOML files. TTS providers should support a wide range of distinct voices so every character sounds different.
- **TTS as a first-class engine feature:** Voice synthesis is built into the engine, not a plugin. The engine provides fast, reliable TTS with support for both API-based providers (ElevenLabs, OpenAI TTS) and embedded TTS engines for offline play.
- Automatic music ducking during dialog with configurable fade curves
- SFX priority system per audio channel

---

## Inventory System

### Core Mechanics

Classic adventure game inventory: pick up, drop, use, combine, give, examine. Items defined in TOML files with:
- `[item]` — id, name, icon art, custom cursor art, description text
- `[inspect]` — detail art for zoom/inspection view, rotate/zoom options
- `[combinations]` — map of other item IDs to results (new item + trigger script) or failure messages
- `[use_on]` — map of hotspot/NPC IDs to script triggers

### UI

- Scrollable inventory bar or grid layout (configurable per project)
- Hover descriptions
- Item inspection panel with zoomed detail art
- Item used as cursor when dragged for use-on interactions

### Modern Quality-of-Life

- Combination hints — subtle highlight on valid combination targets
- "Already tried" memory — tracks failed combinations so player knows what they've attempted
- Favorites / recent items for quick access in large inventories
- Arbitrary key-value item properties for game-specific data
- Python-scriptable combination logic and UI layout
- Event hooks: `on_pickup`, `on_combine`, `on_use`, `on_drop`

---

## Dev Tools

### Virelai Editor (virelai_editor)

Standalone scene layout application built with egui. Panels:

- **Scene Tree** (left) — hierarchical view of room contents: layers, hotspots, walk areas, characters, exits, walkbehinds. Asset browser below.
- **Viewport** (center) — visual scene editing canvas. Toolbar for modes: Select, Hotspot, Walk Area, Walkbehind, Exit, NPC. Grid overlay. Zoom/pan. Background art rendered with hotspot regions, walk areas, and NPC positions as colored overlays.
- **Inspector** (right) — property editor for selected entity. Position, sprite, dialog reference, actions, script hooks. AI profile toggle.
- **Bottom Panel** — tabbed: Console, Asset Tracker, Animation Preview, Dialog Graph, Event Log.
- **Play Button** — launches scene directly from editor for rapid iteration.

### Debug Overlay (virelai_debug)

In-engine overlay toggled at runtime:

| Feature | Description |
|---------|-------------|
| Visual overlays | Toggle: hotspot regions, walk area polygons, walkbehind baselines, exit zones, NPC paths, scaling zones, nav mesh |
| Runtime inspector | Inspect/modify any entity live. Teleport player. Set/clear flags. Give items |
| Performance stats | FPS, frame time graph, draw calls, texture memory, GPU stats, script execution time, AI latency |
| Console | In-game command console (~ key). Run Python commands live. Full engine API access |
| Event log | Real-time filterable stream of all engine events |
| Hot reload | File watcher (notify crate). Edit scenes, dialogs, scripts, art — changes reflect instantly |

---

## Plugin System

### Tier 1: Python Scripting

For game logic, mods, and content authoring.

- **API access:** Full engine API — scenes, dialog, inventory, audio, camera, flags, AI
- **Event system:** Subscribe to engine events via decorators (`@on_event`, `@on_combine`, etc.)
- **Context object:** `ctx` parameter provides access to player, inventory, flags, camera, dialog, audio
- **Safety:** Sandboxed by default — no filesystem/network access unless configured
- **Distribution:** Drop `.py` files in `scripts/` folder
- **Hot reload:** Edit script → engine reloads instantly

### Tier 2: Native Plugins (Rust / C ABI)

For engine-level extensions and performance-critical systems.

- **Trait interfaces:** `RenderPlugin`, `AudioPlugin`, `InputPlugin`, `AssetLoader`, `ScenePlugin`
- **Registration:** `#[virelai_plugin]` proc macro for discovery
- **Safety:** Loaded at startup, versioned API, ABI stability via C FFI layer
- **Distribution:** Compiled `.dll`/`.so`/`.dylib` + `plugin.toml` manifest
- **Use cases:** Custom renderers, audio engines, input device support, format loaders, AI backends

### Plugin Discovery & Loading

1. Engine scans `plugins/` directory
2. Reads each `plugin.toml` manifest (name, version, type, engine_version compatibility, entry point, provides)
3. Checks version compatibility
4. Resolves dependency order
5. Loads native plugins first, registers Python scripts second
6. Fires `plugin.loaded` event

Plugins configured per-project in `project.toml` under `[plugins]` with optional per-plugin settings.

---

## Asset Pipeline

### Flow

Source → Import → Process → Track → Pack → Runtime

1. **Source:** Raw files — .png, .ogg, .toml, .ron, .py, .skel, .atlas
2. **Import:** Format detection, validation, metadata extraction
3. **Process:** Texture compression, atlas generation, audio transcoding (per-platform)
4. **Track:** Hash fingerprinting (SHA-256), dependency graph, change detection
5. **Pack:** `.vpak` archive format with zstd compression, per-platform variants
6. **Runtime:** Lazy loading, streaming for large backgrounds, in-memory cache, hot reload in dev mode

### Asset Tracking

SQLite manifest database (`assets.db`) with entries for each asset:
- Path, type, hash fingerprint, file size
- Import timestamp, referenced-by list (dependency graph)
- Status (current, modified, missing)

Features:
- **Change detection:** Hash-based, only re-process modified assets on build
- **Dependency graph:** Knows which rooms/characters use which assets
- **Missing asset alerts:** Editor warns if a room references a deleted file
- **Unused asset report:** Find orphaned files not referenced by any scene
- **Size analysis:** Breakdown by type, room, per-platform build sizes
- **Version tracking:** Asset history, diff what changed between builds

### Supported Formats

| Type | Formats |
|------|---------|
| Images | PNG, WebP, PSD (layer import) |
| Audio | OGG Vorbis, WAV, MP3, FLAC |
| Sprite sheets | Custom .atlas format, TexturePacker JSON |
| Skeletal animation | Spine (requires license), DragonBones (free), custom format |
| Data | RON (scenes), TOML (dialogs, items, config) |
| Scripts | Python (.py) |

---

## Project Structure

### Directory Layout

```
my-adventure-game/
  project.toml            # Project configuration hub
  art/
    rooms/                 # Hand-painted backgrounds, foregrounds, walkbehind masks
    characters/            # Sprite sheets, atlas files, skeletal data
    items/                 # Item icons and detail art
    ui/                    # UI elements, fonts
    cursors/               # Custom cursor art
  audio/
    music/                 # Background music tracks
    sfx/                   # Sound effects
    voice/                 # Voice files organized per character
  data/
    rooms/                 # Room definition .ron files
    items/                 # Item definition .toml files
    characters/            # Character definition files
  dialogs/                 # Dialog .toml files per character
  scripts/                 # Python game logic scripts
  plugins/                 # Project-local plugins
  saves/                   # Save game files
  build/                   # Compiled output per platform
```

### Project Configuration (project.toml)

Single file configuring all engine behavior:
- `[project]` — name, version, engine version, author, start room
- `[display]` — resolution, pixel art mode, fullscreen
- `[interaction]` — style (verb_coin, verb_bar, single_click, custom), verb list
- `[ai]` — enabled, backend, model, fallback behavior
- `[input]` — controller support, touch support
- `[plugins]` — plugin dependencies and per-plugin config
- `[build]` — target platforms, asset packing, compression

### Multi-Project Management

- **Project registry:** `~/.virelai/projects.toml` lists known projects. Editor shows project switcher on launch.
- **Shared asset libraries:** Optional cross-project asset sharing via `asset_libs` paths in project.toml.
- **Templates:** `virelai new --template classic|modern|minimal` scaffolds a project with default structure, sample room, and starter scripts.

---

## Cross-Platform Build System

### CLI

```
virelai run                      # Dev mode (hot reload, debug overlay)
virelai editor                   # Launch scene editor
virelai check                    # Validate project (missing assets, broken refs)
virelai build --target windows   # Build for Windows (.exe + .vpak)
virelai build --target web       # Build for Web (WASM + .vpak + index.html)
virelai build --target android   # Build for Android (.apk)
virelai build --all              # Build all configured targets
virelai pack                     # Pack assets only
virelai dist --target steam      # Package for Steam distribution
virelai dist --target itch       # Package for itch.io distribution
```

### Platform Targets

| Platform | Renderer | Audio | Input | Output | Toolchain |
|----------|----------|-------|-------|--------|-----------|
| **Windows** (Tier 1 — day 1) | wgpu → DX12/Vulkan | WASAPI via kira | XInput + DirectInput | .exe + .vpak | cargo build --target x86_64-pc-windows-msvc |
| **Web** (Tier 2 — fast follow) | wgpu → WebGPU (WebGL2 fallback) | Web Audio API | Gamepad API + touch | .wasm + .js + index.html | wasm-pack / trunk |
| **Android** (Tier 3 — future) | wgpu → Vulkan | AAudio | Touch + gestures | .apk | cargo-ndk |
| **iOS** (Tier 3 — future) | wgpu → Metal | AVAudioEngine | Touch + gestures | .ipa | cargo-xcode |
| macOS (Tier 3 — future) | wgpu → Metal | CoreAudio | — | Universal binary | — |
| Linux (Tier 3 — future) | wgpu → Vulkan | PipeWire/ALSA | — | AppImage/Flatpak | — |
| Console (Tier 4 — future) | Platform-specific | Platform-specific | — | — | NDA SDKs |

Platform tiers reflect implementation order, not architectural priority. The engine is designed for all platforms from the start (wgpu abstraction, input mapping, etc.) — the tiers only govern when each platform is tested and shipped. Tier 1 is the primary development target, Tier 2 follows once the core engine stabilizes, Tier 3 once the engine is feature-complete.

### Python on Web — Strategy

PyO3 targets CPython's C API and does not compile to `wasm32-unknown-unknown`. The web platform uses a different Python strategy:

**Chosen approach: RustPython compiled to WASM.**

RustPython is a Python 3 interpreter written in Rust that compiles natively to WASM alongside the engine (same `wasm32-unknown-unknown` target). Tradeoffs:

| | RustPython (chosen) | Pyodide (rejected) |
|---|---|---|
| WASM target | Same as engine (`wasm32-unknown-unknown`) | Requires Emscripten (`wasm32-unknown-emscripten`) |
| Bundle size | ~2-3 MB | ~20 MB+ |
| Stdlib | Partial (sufficient for game scripting) | Near-complete |
| Performance | Slower than CPython | CPython-speed |
| Integration | Native Rust integration | Complex cross-WASM bridge |

**Mitigation for stdlib gaps:** The `virelai` Python API is the primary interface for game scripts — it does not rely on CPython-specific stdlib modules (no `ctypes`, `multiprocessing`, `tkinter`, etc.). Scripts use engine-provided APIs, not arbitrary Python packages. A compatibility test suite validates that all engine API functions work under both PyO3 (desktop) and RustPython (web).

**Fallback:** If a game script uses unsupported stdlib features on web, the engine logs a warning and skips the script. Games targeting web should test with `virelai check --target web` which runs scripts through RustPython validation.

### Distribution

- **Steam:** Steamworks SDK integration, achievement hooks, cloud saves
- **itch.io:** Butler upload, HTML5 embed for web builds
- **App stores:** Standard .apk/.ipa packaging

---

## Save System

- **State snapshot:** Captures current room, player position, all flags, inventory contents, dialog history, NPC states, and AI conversation context. Serialized as compressed RON.

**Note on script state:** Python scripts are NOT serialized mid-execution. Instead, scripts must be designed as event-driven handlers that read and write their state to the game's flag system. When a save is loaded, the engine restores all flags and the script environment reinitializes. Long-running script sequences (e.g., multi-step cutscenes) should use a state machine pattern with flags marking progress, not blocking loops. The engine provides `ctx.flags` as the canonical persistence layer for script state.
- **Save slots:** Configurable count (default 20). Auto-save on room transitions. Quick-save/load hotkeys.
- **Metadata:** Each save includes screenshot thumbnail, timestamp, play time, and game version.
- **Cross-platform format:** Same save file format across all platforms.
- **Version migration:** Save files include game version. Migration system updates saves when game content changes. Graceful fallback if referenced rooms/items no longer exist.

---

## Error Handling & Resilience

The engine follows a "never crash, always degrade" philosophy. Each subsystem has defined failure modes:

| Subsystem | Failure | Response |
|-----------|---------|----------|
| Asset loading | File missing or corrupt | Log error, substitute placeholder (magenta checkerboard for textures, silence for audio). Editor shows missing asset alert. |
| Python script | Uncaught exception | Isolate to the failing script. Log full traceback to console and event log. Other scripts continue. Engine does not halt. |
| AI backend | Unreachable or timeout (>5s) | Fall back to authored `fallback` text on the dialog node. Log warning. Continue dialog flow. |
| Plugin (native) | Crash / panic | Catch at FFI boundary. Disable the plugin for the rest of the session. Log error. Fire `plugin.error` event. |
| Save file | Corrupt or version mismatch | Detect via checksum. If corrupt, refuse to load and show error to player. If version mismatch, attempt migration; if migration fails, refuse gracefully. |
| Room loading | Invalid RON / missing references | Load what is valid, substitute placeholders for missing assets. Log all errors. In editor, highlight broken references. |
| Hot reload | File watcher detects invalid edit | Reject the reload, keep previous valid state. Log parse errors to console. |

**Debug mode** surfaces all errors prominently (console overlay, event log). **Release mode** suppresses non-critical warnings but logs to a `virelai.log` file for debugging.

---

## Localization

Localization is supported through a string table system integrated with the dialog and UI modules:

- **String tables:** `locales/en.toml`, `locales/fr.toml`, etc. Key-value pairs for all player-facing text (dialog, UI labels, item names, descriptions).
- **Dialog integration:** Dialog nodes reference string keys instead of inline text. Voice files organized per locale: `audio/voice/en/innkeeper/`, `audio/voice/fr/innkeeper/`.
- **Font support:** Unicode-aware text rendering. Font configuration per locale for CJK character sets and RTL languages. Fallback font chains.
- **AI dialog:** AI nodes receive a `locale` parameter in context assembly. LLM generates in the target language. Character profiles can include per-locale speech style notes.
- **Locale selection:** Configured in `project.toml` (`[localization]` section) with supported locales list and default. Runtime language switching supported.
- **Tooling:** `virelai check --locale fr` validates that all string keys have translations for a given locale. Missing translations fall back to the default locale with a log warning.

---

## Accessibility

Minimum accessibility features built into the engine:

- **Keyboard navigation:** Full keyboard control for all interaction styles. Tab through hotspots, Enter to interact, arrow keys for dialog choices. Configurable bindings.
- **Subtitle system:** All dialog text displayed with configurable: font size, background opacity, speaker name labels, color per speaker. Subtitle preferences persist across sessions.
- **High contrast mode:** Optional high-contrast outlines on hotspots and interactive objects. Toggled in settings.
- **Input remapping:** All actions remappable via settings. Controller and keyboard bindings independently configurable.
- **Screen reader hooks:** UI text elements expose accessible labels. Dialog text can be piped to the OS screen reader API (platform-specific, best-effort).
- **Colorblind assist:** Optional icon overlays on color-dependent puzzle elements. Configurable per project.

---

## Data Format Rationale

The engine uses two human-readable formats for different purposes:

- **RON (Rusty Object Notation)** — used for scene/room definitions. RON maps naturally to Rust structs and enums, supports nested data (layers, hotspot lists, polygon coordinates), and provides type annotations. Scene files are deeply nested and benefit from RON's expressiveness with tuples, enums, and optional fields.
- **TOML** — used for configuration (`project.toml`, `plugin.toml`), dialog files, and item definitions. TOML excels at flat/shallow key-value structures and is more widely known by non-Rust developers. Dialog files and item definitions are primarily flat tables with optional sections, which TOML handles cleanly.

**Rule of thumb:** If the data mirrors a Rust struct hierarchy, use RON. If the data is configuration-like (key-value, sections), use TOML. Game developers only need to learn TOML for content authoring — RON files are primarily generated/edited by the visual editor.

---

## Summary of Key Decisions

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Language | Rust | Memory safety, performance, best WASM story, modern tooling |
| Renderer | wgpu | Targets all platforms including WebGPU natively |
| Architecture | Cargo workspace, one crate per domain | Compile what you need, test in isolation, swap implementations |
| Communication | Typed event bus | Loose coupling, Python scripts hook same bus |
| Shared types | `virelai_core` crate | Common types, event definitions, error types shared across all crates |
| Data format | RON (scenes) + TOML (content) | RON for nested struct data (scenes), TOML for flat config/content (dialogs, items) |
| Platform tiers | Windows (T1), Web (T2), Mobile/macOS/Linux (T3) | Architecture supports all from day 1; tiers govern shipping order |
| Python on WASM | RustPython (not Pyodide) | Same WASM target as engine, smaller bundle, native Rust integration |
| Error handling | "Never crash, always degrade" | Placeholder assets, script isolation, AI fallback, plugin fault boundaries |
| AI integration | Core crate, feature-gated, per-node granularity | Modern differentiator, opt-in at every level |
| Scripting | Python via PyO3 | Accessible, huge ecosystem, familiar to game devs |
| Native plugins | Rust traits + C ABI | Engine-level extensibility with ABI stability |
| Editor | egui standalone app | Works cross-platform, immediate mode, fast iteration |
| Asset tracking | SQLite manifest | Dependency graph, change detection, unused asset reports |
| Project config | Single project.toml | One file controls everything, human-readable |
