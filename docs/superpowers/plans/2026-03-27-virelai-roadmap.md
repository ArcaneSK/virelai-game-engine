# Virelai Engine — Implementation Roadmap

**Spec:** `docs/superpowers/specs/2026-03-27-virelai-engine-design.md`

Each phase produces working, testable software. Phases are sequential — each builds on the previous.

**After every phase:** Update `README.md` with any new CLI commands, data formats, controls, editor features, or architectural changes introduced by that phase. The README is the single source of truth for how to build, run, and use the engine.

## Phase 1: Foundation & Window
**Crates:** `virelai_core`, `virelai_render` (basics), `virelai_input` (basics)
**Milestone:** Window opens, clears to a color, handles keyboard/mouse input, events flow through the bus.
**Plan:** `2026-03-27-phase1-foundation.md`

## Phase 2: Rendering & Sprites
**Crates:** `virelai_render` (full), `virelai_anim`
**Milestone:** Load and display a background image with parallax layers. Render an animated sprite (walk cycle) on screen. Camera follows sprite. Walkbehind depth sorting works.
**Depends on:** Phase 1

## Phase 3: Scenes & Navigation
**Crates:** `virelai_scene`, `virelai_audio`
**Milestone:** Load a room definition from RON. Walk areas with A* pathfinding. Click to walk. Hotspots respond to interaction. Scene transitions. Background music plays.
**Depends on:** Phase 2

## Phase 4: Adventure Game Systems
**Crates:** `virelai_dialog`, `virelai_inventory`
**Milestone:** Dialog trees load from TOML and play through. Choices work. Inventory bar displays, items can be picked up, combined, used on hotspots. Flags gate dialog choices and hotspot visibility.
**Depends on:** Phase 3

## Phase 5: Project & Assets
**Crates:** `virelai_project`, `virelai_asset`
**Milestone:** Project loads from `project.toml`. Asset tracker catalogs files. Hot reload works. Save/load game state. `virelai run` and `virelai check` CLI commands work.
**Depends on:** Phase 4

## Phase 6: AI Dialog
**Crates:** `virelai_ai`
**Milestone:** AI dialog nodes generate responses via HTTP API backend (OpenAI-compatible, covers OpenAI, Anthropic, llama.cpp server, Ollama). Constraints and validation work. Fallback to scripted text on failure. Per-node enable/disable. Character AI profiles with personality, speech style, knowledge, and secrets.
**Depends on:** Phase 4
**Future:** Embedded model support (in-process via FFI) planned for a later phase.

## Phase 7: Dev Tools
**Crates:** `virelai_debug`, `virelai_editor`
**Milestone:** Debug overlay shows hotspots, walk areas, perf stats. Console accepts Python commands. Scene editor opens, displays rooms, allows placing hotspots and editing walk areas.
**Depends on:** Phase 5

## Phase 8: Python Scripting
**Crates:** Cross-cutting (PyO3 integration into core + all game systems)
**Milestone:** Python scripts can subscribe to events, manipulate inventory, trigger dialog, control camera, control characters, trigger animations, control mini-games. Incorporate scripts in editor to attach to objects and events. Have full built-in functions. Editing scripts in editor opens external IDE window. Hot reload for scripts.
**Depends on:** Phase 5, Phase 7

## Phase 9: Plugin System
**Crates:** Cross-cutting (native plugin API, packaging)
**Milestone:** Native plugins load from `plugins/` directory. `virelai build` produces distributable packages. Localization string tables work.
**Depends on:** Phase 7, Phase 8

## Phase 10: Multi-Project Workflow
**Crates:** Extensions to `virelai_project`, `virelai_editor`
**Milestone:** `virelai new <name>` scaffolds a complete game project directory with project.toml, standard folder structure, and starter files. Editor startup screen shows Open Project, Recent Projects, and New Project options. Recent projects list persisted at `~/.virelai/recent_projects.toml`. Each game project is a self-contained directory — no central registry, fully portable.
**Depends on:** Phase 5, Phase 7b (editor)
**Details:**
- `virelai new` creates: project.toml (pre-filled with name and defaults), data/rooms/, dialogs/, data/items/, art/, audio/, saves/
- Editor without `--project` shows a welcome/startup screen instead of searching for project.toml
- Recent projects tracked per-user (not per-project) in `~/.virelai/recent_projects.toml`
- Opening a project adds it to recents; list capped at 20 entries
- `virelai new` optionally accepts a `--template` flag for starter templates (basic, demo) — templates deferred to a later phase, initially just scaffolds an empty project

## Phase 11: Voice & TTS
**Crates:** `virelai_voice` (or extension of `virelai_audio` + `virelai_ai`)
**Milestone:** Per-character voice profiles with unique voices. TTS integration for AI-generated dialog nodes (preferred locally generated with a highly efficient cutting edge open TTS model, but fallbacl option - API-based: ElevenLabs, OpenAI TTS, or similar). Pre-recorded voice playback with text-audio sync. Lip-sync support (Rhubarb format). Voice selection configurable per character in dialog TOML files. Embedded TTS engine support for offline play.
**Depends on:** Phase 6, Phase 3 (audio)
**Design goals:** Fast and reliable voice synthesis. Wide range of distinct voices so every NPC sounds unique. Built-in to the engine, not a plugin — voice is a first-class feature.

## Phase 12: Lighting, Particles & Effects
**Crates:** `virelai_lighting` (new), extensions to `virelai_render`, `virelai_script`
**Milestone:** Full 2D lighting system with ambient room tint, point lights (candles, torches, lamps) with configurable radius, color, intensity, and falloff curves. Lights illuminate characters and objects as they pass through — sprites brighten and tint in the light cone. Glow/bloom effects with soft halos around light sources. Particle system for sparks, embers, dust, fire, magic effects attached to lights or standalone. Animated lights (flicker, pulse, color shift) and scriptable lights (Python controls position, color, intensity, on/off). Shadow regions and dynamic shadow casting from walk-behind objects. Day/night cycle with global ambient transitions. Light map rendered as a separate pass with additive/multiplicative blending over the scene.
**Depends on:** Phase 2 (Rendering), Phase 8 (Python Scripting)
**Details:**
- Light map pass: second wgpu render target composited over the scene via blend modes
- Point lights rendered as soft circular gradients with configurable falloff (linear, quadratic, custom curve)
- Characters passing through lights get illuminated — sprite tint changes based on nearby light sources
- Particle emitter system: attach to lights (torch sparks, candle embers) or place standalone (dust motes, rain, snow, magic sparkles)
- Particle properties: lifetime, velocity, gravity, size over time, color over time, emission rate, spread angle
- Lights defined in room RON files: position, color, radius, intensity, falloff, flicker parameters
- Python scripting: `ctx.lights.create()`, `ctx.lights.set_position()`, `ctx.lights.set_color()`, `ctx.lights.set_intensity()`, `ctx.lights.animate()`, `ctx.particles.emit()`
- Editor integration: place lights visually in the viewport, preview light radius and color, adjust falloff curves in inspector
- Day/night: global ambient color that transitions over time or via script triggers, affects all lights
- Ambient light per room: base tint/brightness set in room definition (warm tavern orange, cold blue moonlight)
- Shadow regions: areas behind walkbehind objects that block light, creating dark patches
- Performance: light map resolution can be lower than scene resolution for speed, particle count caps configurable
