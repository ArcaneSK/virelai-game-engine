# Phase 4: Adventure Game Systems — Design Specification

**Date:** 2026-04-12
**Status:** Draft
**Depends on:** Phase 3 (Scenes & Navigation)

## Overview

Phase 4 adds the core adventure game mechanics: dialog trees, inventory, a verb-based interaction model, flag-gated game state, and bitmap text rendering. Two new crates (`virelai_dialog`, `virelai_inventory`) plus extensions to existing crates.

**Milestone:** Dialog trees load from TOML and play through with branching choices. Inventory panel toggles on/off, items can be picked up, combined, and used on hotspots. Flags gate dialog choices and hotspot visibility. Verb bar and verb coin let the player choose actions. Bitmap font renders all text in-game.

## Architecture

**Approach:** Event-driven with typed events (extending existing `EngineEvent` enum). Systems communicate through the event bus. The game loop manages an interaction state machine (Explore, Dialog, InventoryPanel, VerbCoin).

**New crates:**
- `virelai_dialog` — dialog file parsing (TOML), tree navigation, dialog state
- `virelai_inventory` — item definitions (TOML), item registry, inventory storage

**Extended crates:**
- `virelai_core` — new event variants, `Verb` enum
- `virelai_scene` — `FlagStore` module, extended `HotspotDef` with dialog/item/visibility fields
- `virelai_render` — `BitmapFont` module, `TextBox` widget

**New workspace dependencies:** `toml = "0.8"`

---

## 1. Flag System

Lives in `virelai_scene` as a new module `flags.rs`. Stored in `SceneManager` so flags persist across room transitions.

### FlagStore

```
FlagStore {
    flags: HashMap<String, bool>
}
```

**Methods:**
- `set(key, value)` — insert or update flag
- `get(key) -> bool` — returns false if flag doesn't exist
- `check_all(conditions: &[String]) -> bool` — returns true if all listed flags are true, or if the list is empty

**Condition model:** A `Vec<String>` of flag names that must all be true. No boolean expression parser. If a choice requires `["has_key", "talked_to_guard"]`, both must be true. Empty conditions = always satisfied.

### Extended Events

New variants added to `EngineEvent`:

```
HotspotInteracted { hotspot_id: String }
DialogStarted { character_id: String }
DialogNodeReached { node_id: String, text: String }
DialogChoiceSelected { choice_index: usize }
DialogEnded { character_id: String }
ItemPickedUp { item_id: String }
ItemRemoved { item_id: String }
ItemUsedOnHotspot { item_id: String, hotspot_id: String }
VerbChanged { verb: Verb }
```

### Verb Enum

Defined in `virelai_core`:

```
enum Verb { Look, Take, Use, TalkTo }
```

Default: `Use`.

---

## 2. Verb System

Thin UI concern — a `VerbState` struct in the game loop, not a separate crate.

```
VerbState {
    active_verb: Verb,
    coin_visible: bool,
    coin_position: Vector2,
}
```

### Verb Bar

Rendered at bottom of screen (always visible). Four clickable buttons with text labels ("Look", "Take", "Use", "Talk"). Left-click a button sets the active verb. Active button is highlighted (different background color).

### Verb Coin

Right-click anywhere in the world opens a radial popup at cursor position with the four verbs arranged in a diamond. Click a verb to select it and close the coin. Click away to close without changing.

### Interaction Flow

- Active verb defaults to `Use`
- **Left-click on hotspot:** walk to `walk_to` point, then apply active verb:
  - `Look` — show hotspot's "look" action text in a TextBox
  - `TalkTo` — start dialog if hotspot has `dialog_ref`, else show "I can't talk to that."
  - `Take` — pick up item if hotspot has `pickup_item`, else show "I can't take that."
  - `Use` — if player has a selected inventory item, look up `use_on` in the item registry. If no item selected, show hotspot's "interact" action text.
- **Left-click on empty walk area:** walk there (ignores current verb)
- **Right-click:** open verb coin (world mode) or examine item (inventory mode)
- Cursor tints based on active verb (color overlay on sprite, no custom cursor images)

---

## 3. Dialog System (`virelai_dialog`)

### Data Format — TOML per character

```toml
[meta]
character_id = "innkeeper"
portrait = "innkeeper_portrait.png"

[[nodes]]
id = "greeting"
type = "say"
text = "Welcome to the tavern, stranger!"
next = "greeting_choices"
sets = []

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
id = "ship_talk"
type = "say"
text = "Aye, a fine vessel she was..."
next = "greeting_choices"
sets = ["talked_about_ship"]

[[nodes]]
id = "goodbye"
type = "say"
text = "Safe travels!"
```

### Node Types (Phase 4)

- **say** — NPC speaks `text`. Auto-advances to `next` node (if set) after player clicks to continue. Can set flags via `sets` list.
- **choice** — Displays `text` as prompt, then a list of choices. Each choice has `text`, `next` node id, and optional `requires` (flag list). Choices with unmet requirements are hidden. Player clicks a choice to advance.

Node types `anchor`, `bark`, `ai` are deferred to Phase 6.

### Types

- `DialogFile` — `meta: DialogMeta` + `nodes: Vec<DialogNode>`. Parsed from TOML.
- `DialogMeta` — `character_id: String`, `portrait: Option<String>`.
- `DialogNode` — `id`, `node_type: NodeType` (Say/Choice), `text`, `choices: Vec<DialogChoice>`, `next: Option<String>`, `sets: Vec<String>`.
- `DialogChoice` — `text: String`, `next: String`, `requires: Vec<String>`.
- `DialogEngine` — holds loaded files (`HashMap<String, DialogFile>`). Methods:
  - `load_file(path) -> VirelaiResult<()>`
  - `start_dialog(character_id, start_node_id) -> Option<DialogState>`
  - `get_node(character_id, node_id) -> Option<&DialogNode>`
  - `available_choices(node, flags: &FlagStore) -> Vec<(usize, &DialogChoice)>` — filters by flag requirements
- `DialogState` — `character_id: String`, `current_node_id: String`, `finished: bool`.
  - `advance(choice_index, engine, flags) -> DialogState` — moves to next node based on choice or `next` field. Returns updated state.

### Design Principle

DialogEngine is **stateless w.r.t. game state**. It doesn't hold flags, emit events, or touch the event bus. It parses files and navigates trees. The game loop checks conditions (via FlagStore), renders UI, and emits events. This keeps the dialog crate testable in isolation.

---

## 4. Inventory System (`virelai_inventory`)

### Item Definition — TOML per item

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

### Types

- `ItemDef` — `id`, `name`, `description`, `icon`, `combinations: Vec<ItemCombination>`, `use_on: Vec<ItemUseOn>`.
- `ItemCombination` — `with: String` (other item id), `result: String` (new item id), `text: String`.
- `ItemUseOn` — `hotspot: String`, `text: String`, `sets: Vec<String>` (flags to set), `removes_item: bool`.
- `ItemRegistry` — holds all loaded items (`HashMap<String, ItemDef>`). Methods:
  - `load_file(path) -> VirelaiResult<()>`
  - `get(id) -> Option<&ItemDef>`
  - `find_combination(item_a, item_b) -> Option<&ItemCombination>` — checks both directions (A+B and B+A)
  - `find_use_on(item_id, hotspot_id) -> Option<&ItemUseOn>`
- `Inventory` — player's items, `Vec<String>` of item IDs. Methods:
  - `add(id)`, `remove(id) -> bool`, `has(id) -> bool`, `items() -> &[String]`, `count() -> usize`

### Design Principle

Same as dialog — `ItemRegistry` and `Inventory` are pure data. No events, no rendering. The game loop orchestrates combinations, use-on checks, and event emission.

### Inventory Panel UI

- **Toggle:** Press `Tab` or click inventory icon in verb bar
- **Appearance:** Overlay panel at center-ish screen position, semi-transparent background, grid of item slots
- **Item slots:** Procedural colored rectangles (like sprite sheet) with item name rendered via bitmap font
- **Interaction:**
  - Click item → selects it (highlighted border). Click again → deselects.
  - With item selected, close panel → active verb becomes `Use`, cursor shows item name. Next left-click on hotspot applies the selected item.
  - Right-click item → shows item description in TextBox (examine)

---

## 5. Bitmap Font & Text Rendering

New module in `virelai_render`: `bitmap_font.rs`.

### BitmapFont

Hardcoded pixel font (8x8 glyphs). Each glyph is a grid of on/off pixels baked into a single texture atlas at startup. Covers ASCII 32–126 (space through tilde).

```
BitmapFont {
    texture_index: usize,      // Index into renderer's texture array
    glyph_width: u32,          // 8
    glyph_height: u32,         // 8
    columns: u32,              // Glyphs per row in atlas
}
```

**Methods:**
- `new(renderer) -> Self` — generates the font texture atlas procedurally and registers it
- `measure_text(text, scale) -> (f32, f32)` — returns pixel dimensions
- `draw_text(renderer, text, position, color, scale, depth)` — queues DrawCommands for each character glyph

### TextBox

A higher-level widget for displaying text blocks.

```
TextBox {
    rect: Rect,
    text: String,
    font_scale: f32,
    bg_color: Color,
    text_color: Color,
}
```

**Methods:**
- `new(rect, text, font_scale)` — creates with default colors (dark bg, white text)
- `with_choices(rect, prompt, choices, font_scale)` — creates a choice dialog box with numbered options
- `render(renderer, font, depth)` — draws background rect + word-wrapped text
- `choice_at_click(position) -> Option<usize>` — hit-test for choice selection

### Where Text Rendering Is Used

- Dialog: NPC text + numbered choice list
- Verb bar: button labels
- Verb coin: radial labels
- Inventory panel: item names in slots
- Hotspot hover: name tooltip near cursor (replaces window title approach from Phase 3)
- Action feedback: "I can't take that", combination result text, etc.

---

## 6. Hotspot Extensions

New optional fields in `HotspotDef` (RON), all with defaults for backward compatibility:

- `dialog_ref: Option<String>` — character ID whose dialog starts on `TalkTo`. Default: `None`.
- `pickup_item: Option<String>` — item ID added to inventory on `Take`. Default: `None`.
- `visible_when: Vec<String>` — flag conditions for visibility. Default: `[]` (always visible).
- `interactable_when: Vec<String>` — flag conditions for interactability. Default: `[]` (always interactable).

Existing `tavern.ron` and `street.ron` parse unchanged since all new fields have serde defaults.

---

## 7. Game Loop Integration

### Interaction State Machine

```
Explore  --(right-click)--> VerbCoin --(select/cancel)--> Explore
Explore  --(left-click hotspot)--> WalkTo --> ApplyVerb --> [ShowText | Dialog | Pickup] --> Explore
Explore  --(Tab)--> InventoryPanel --(select item/close)--> Explore
Dialog   --(click choice/continue)--> Dialog --> ... --> Explore
```

While in `Dialog` or `InventoryPanel` mode, world clicks are ignored.

### App Struct Additions

```
verb_state: VerbState
dialog_engine: DialogEngine
dialog_state: Option<DialogState>
item_registry: ItemRegistry
inventory: Inventory
inventory_visible: bool
selected_item: Option<String>
bitmap_font: BitmapFont
active_text_box: Option<TextBox>
```

FlagStore added to SceneManager (already exists in the struct).

### Render Depth Order

1. Room background (depth 0-2)
2. Player sprite (depth = foot_y)
3. Hotspot hover tooltip (depth 900)
4. Verb bar (depth 950)
5. Inventory panel overlay (depth 960)
6. Verb coin (depth 970)
7. Dialog text box / action text (depth 980)

---

## 8. New Crate Dependencies

```toml
# Workspace root Cargo.toml additions:
toml = "0.8"
virelai_dialog = { path = "crates/virelai_dialog" }
virelai_inventory = { path = "crates/virelai_inventory" }

# virelai_dialog/Cargo.toml
[dependencies]
virelai_core = { workspace = true }
serde = { workspace = true }
toml = { workspace = true }
log = { workspace = true }

# virelai_inventory/Cargo.toml
[dependencies]
virelai_core = { workspace = true }
serde = { workspace = true }
toml = { workspace = true }
log = { workspace = true }
```

Note: `virelai_inventory` does NOT depend on `virelai_render`. The inventory panel rendering is handled by the game loop using `BitmapFont` + `DrawCommand`, not by the inventory crate itself.

---

## 9. File Structure

```
crates/
  virelai_core/src/
    events.rs          # Extended EngineEvent enum, Verb enum
  virelai_scene/src/
    flags.rs           # FlagStore (new module)
    room.rs            # Extended HotspotDef fields
    scene_manager.rs   # Holds FlagStore
  virelai_render/src/
    bitmap_font.rs     # BitmapFont, TextBox (new module)
  virelai_dialog/
    Cargo.toml
    src/
      lib.rs
      dialog.rs        # DialogFile, DialogNode, DialogChoice, NodeType
      engine.rs        # DialogEngine, DialogState
    tests/
      dialog_test.rs
  virelai_inventory/
    Cargo.toml
    src/
      lib.rs
      item.rs          # ItemDef, ItemCombination, ItemUseOn
      registry.rs      # ItemRegistry
      inventory.rs     # Inventory
    tests/
      item_test.rs
      inventory_test.rs
test_data/
  dialogs/
    innkeeper.toml     # Test dialog file
  items/
    rusty_key.toml     # Test item file
test_rooms/
  tavern.ron           # Updated with dialog_ref, pickup_item
  street.ron           # Updated with new fields (defaults)
src/
  main.rs              # Rewritten: verb system, dialog UI, inventory UI, bitmap font
```

---

## 10. Error Handling

Follows the existing "never crash, always degrade" philosophy:

- Missing dialog file → log warning, show "..." as dialog text
- Missing item definition → log warning, show placeholder name
- Invalid TOML → `VirelaiError::Scene(...)`, room still loads without that dialog/item
- Flag condition references unknown flag → treated as false
- Hotspot references unknown dialog_ref → "I can't talk to that" response
- Hotspot references unknown pickup_item → "I can't take that" response

---

## 11. Testing Strategy

**Unit tests (per crate):**

`virelai_dialog`:
- Parse TOML dialog file
- Navigate say → choice → say branching
- Filter choices by flag conditions
- Handle missing next node gracefully
- Dialog reaches end (no next, no choices)

`virelai_inventory`:
- Parse TOML item file
- Add/remove items from inventory
- Find combination (both directions)
- Find use_on match
- Combination with missing item returns None

`virelai_scene` (flags):
- Set/get flags
- check_all with empty conditions → true
- check_all with unmet conditions → false

`virelai_render` (bitmap font):
- Font atlas generation produces correct texture dimensions
- measure_text returns expected width/height
- TextBox word-wrapping

**Integration (in main.rs, manual testing):**
- Click verb bar button → verb changes
- Right-click → verb coin appears, select verb
- TalkTo on NPC hotspot → dialog starts, text displays
- Select dialog choice → advances to next node
- Dialog with flag-gated choice → choice hidden when flag unset
- Take item from hotspot → appears in inventory
- Open inventory → see item, select it
- Use selected item on hotspot → action fires, flags set
- Combine two items in inventory → new item appears
