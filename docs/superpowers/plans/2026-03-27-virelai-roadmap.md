# Virelai Engine — Implementation Roadmap

**Spec:** `docs/superpowers/specs/2026-03-27-virelai-engine-design.md`

Each phase produces working, testable software. Phases are sequential — each builds on the previous.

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
**Milestone:** AI dialog nodes generate responses via API backend. Constraints and validation work. Fallback to scripted text on failure. Per-node enable/disable.
**Depends on:** Phase 4

## Phase 7: Dev Tools
**Crates:** `virelai_debug`, `virelai_editor`
**Milestone:** Debug overlay shows hotspots, walk areas, perf stats. Console accepts Python commands. Scene editor opens, displays rooms, allows placing hotspots and editing walk areas.
**Depends on:** Phase 5

## Phase 8: Python Scripting
**Crates:** Cross-cutting (PyO3 integration into core + all game systems)
**Milestone:** Python scripts can subscribe to events, manipulate inventory, trigger dialog, control camera. Hot reload for scripts.
**Depends on:** Phase 5

## Phase 9: Plugin System & Polish
**Crates:** Cross-cutting (native plugin API, packaging)
**Milestone:** Native plugins load from `plugins/` directory. `virelai build` produces distributable packages. Localization string tables work.
**Depends on:** Phase 7, Phase 8
