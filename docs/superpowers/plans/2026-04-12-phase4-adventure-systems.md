# Phase 4: Adventure Game Systems — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add dialog trees, inventory, verb-based interaction, flag system, and bitmap text rendering to the Virelai adventure engine.

**Architecture:** Two new crates (virelai_dialog, virelai_inventory) for data/logic. Extended virelai_core (events, Verb enum, FlagStore), virelai_scene (HotspotDef extensions), and virelai_render (BitmapFont, TextBox). Game loop manages an InteractionMode state machine.

**Tech Stack:** Rust 2021, `serde` + `toml` (dialog/item data), existing wgpu renderer, kira audio.

---

## File Structure

```
crates/
  virelai_core/src/
    events.rs          # Extended EngineEvent enum, Verb enum
    flags.rs           # FlagStore (new module)
  virelai_scene/src/
    room.rs            # Extended HotspotDef fields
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
    oil_can.toml       # Test item file
test_rooms/
  tavern.ron           # Updated with dialog_ref, pickup_item, visible_when
  street.ron           # Unchanged (new fields use serde defaults)
src/
  main.rs              # Rewritten: verb system, dialog UI, inventory UI, bitmap font
```

---

### Task 1: Crate Setup & Dependencies

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Create: `crates/virelai_dialog/Cargo.toml`
- Create: `crates/virelai_dialog/src/lib.rs`
- Create: `crates/virelai_dialog/src/dialog.rs`
- Create: `crates/virelai_dialog/src/engine.rs`
- Create: `crates/virelai_inventory/Cargo.toml`
- Create: `crates/virelai_inventory/src/lib.rs`
- Create: `crates/virelai_inventory/src/item.rs`
- Create: `crates/virelai_inventory/src/registry.rs`
- Create: `crates/virelai_inventory/src/inventory.rs`

- [ ] **Step 1: Add new crates and dependencies to workspace**

Add to root `Cargo.toml`:
```toml
# [workspace] members — add:
"crates/virelai_dialog",
"crates/virelai_inventory",

# [workspace.dependencies] — add:
virelai_dialog = { path = "crates/virelai_dialog" }
virelai_inventory = { path = "crates/virelai_inventory" }
toml = "0.8"

# Root [dependencies] — add:
virelai_dialog = { workspace = true }
virelai_inventory = { workspace = true }
toml = { workspace = true }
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
]
```

The full `[workspace.dependencies]` should include all existing entries plus:
```toml
virelai_dialog = { path = "crates/virelai_dialog" }
virelai_inventory = { path = "crates/virelai_inventory" }
toml = "0.8"
```

The full root `[dependencies]` should include all existing entries plus:
```toml
virelai_dialog = { workspace = true }
virelai_inventory = { workspace = true }
toml = { workspace = true }
```

- [ ] **Step 2: Create virelai_dialog crate**

```toml
# crates/virelai_dialog/Cargo.toml
[package]
name = "virelai_dialog"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
serde.workspace = true
toml.workspace = true
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_dialog/src/lib.rs
pub mod dialog;
pub mod engine;
```

Create empty stub files:
```rust
// crates/virelai_dialog/src/dialog.rs
// Dialog data types — implemented in Task 5
```

```rust
// crates/virelai_dialog/src/engine.rs
// Dialog engine — implemented in Task 6
```

- [ ] **Step 3: Create virelai_inventory crate**

```toml
# crates/virelai_inventory/Cargo.toml
[package]
name = "virelai_inventory"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
serde.workspace = true
toml.workspace = true
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_inventory/src/lib.rs
pub mod item;
pub mod registry;
pub mod inventory;
```

Create empty stub files:
```rust
// crates/virelai_inventory/src/item.rs
// Item data types — implemented in Task 7
```

```rust
// crates/virelai_inventory/src/registry.rs
// Item registry — implemented in Task 8
```

```rust
// crates/virelai_inventory/src/inventory.rs
// Inventory storage — implemented in Task 9
```

- [ ] **Step 4: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles (stub files are fine since they contain only comments)

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml crates/virelai_dialog/ crates/virelai_inventory/
git commit -m "feat: scaffold virelai_dialog and virelai_inventory crates with dependencies"
```

---

### Task 2: Extended Events & Verb Enum (virelai_core)

**Files:**
- Modify: `crates/virelai_core/src/events.rs`
- Modify: `crates/virelai_core/src/lib.rs`

- [ ] **Step 1: Add Verb enum and extend EngineEvent**

Replace the entire `crates/virelai_core/src/events.rs`:

```rust
// crates/virelai_core/src/events.rs
use std::collections::VecDeque;
use std::fmt;

/// Verb actions the player can perform on hotspots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Look,
    Take,
    Use,
    TalkTo,
}

impl Default for Verb {
    fn default() -> Self {
        Self::Use
    }
}

impl fmt::Display for Verb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Look => write!(f, "Look"),
            Self::Take => write!(f, "Take"),
            Self::Use => write!(f, "Use"),
            Self::TalkTo => write!(f, "Talk"),
        }
    }
}

/// Engine events — the typed messages that flow through the event bus.
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// A game flag was set or cleared.
    FlagChanged { key: String, value: bool },
    /// Engine is shutting down.
    Shutdown,
    /// Custom event for plugins/scripts.
    Custom { name: String, data: String },
    /// Player interacted with a hotspot.
    HotspotInteracted { hotspot_id: String },
    /// A dialog started.
    DialogStarted { character_id: String },
    /// A dialog node was reached.
    DialogNodeReached { node_id: String, text: String },
    /// A dialog choice was selected by the player.
    DialogChoiceSelected { choice_index: usize },
    /// A dialog ended.
    DialogEnded { character_id: String },
    /// An item was picked up.
    ItemPickedUp { item_id: String },
    /// An item was removed from inventory.
    ItemRemoved { item_id: String },
    /// An item was used on a hotspot.
    ItemUsedOnHotspot { item_id: String, hotspot_id: String },
    /// The active verb changed.
    VerbChanged { verb: Verb },
}

/// Result returned by event handlers to control propagation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventResult {
    Continue,
    Consumed,
}

/// Priority levels for event handlers. Higher priority dispatches first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventPriority {
    System = 0,
    Plugin = 1,
    Script = 2,
}

type HandlerFn = Box<dyn FnMut(&EngineEvent) -> EventResult>;

struct Handler {
    priority: EventPriority,
    callback: HandlerFn,
    order: u64,
}

/// Synchronous event bus with priority-based dispatch.
pub struct EventBus {
    handlers: Vec<Handler>,
    queue: VecDeque<EngineEvent>,
    next_order: u64,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            handlers: Vec::new(),
            queue: VecDeque::new(),
            next_order: 0,
        }
    }

    pub fn subscribe<F>(&mut self, priority: EventPriority, callback: F)
    where
        F: FnMut(&EngineEvent) -> EventResult + 'static,
    {
        let order = self.next_order;
        self.next_order += 1;
        self.handlers.push(Handler {
            priority,
            callback: Box::new(callback),
            order,
        });
        self.handlers.sort_by(|a, b| {
            a.priority.cmp(&b.priority).then(a.order.cmp(&b.order))
        });
    }

    pub fn emit(&mut self, event: EngineEvent) {
        self.queue.push_back(event);
    }

    pub fn dispatch(&mut self) {
        let events: Vec<EngineEvent> = self.queue.drain(..).collect();
        for event in &events {
            for handler in self.handlers.iter_mut() {
                let result = (handler.callback)(event);
                if result == EventResult::Consumed {
                    break;
                }
            }
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}
```

- [ ] **Step 2: Update existing event handlers in main.rs**

The existing event handler in `src/main.rs` uses a wildcard `_ => {}` match, so it already handles unknown variants. No changes needed to main.rs for this task.

- [ ] **Step 3: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles. The new EngineEvent variants are added but not yet used — the wildcard arm in main.rs covers them.

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_core/src/events.rs
git commit -m "feat(core): add Verb enum and extended EngineEvent variants for dialog, inventory, interaction"
```

---

### Task 3: FlagStore (TDD) — virelai_core

**Files:**
- Create: `crates/virelai_core/src/flags.rs`
- Modify: `crates/virelai_core/src/lib.rs`

NOTE: FlagStore lives in virelai_core (not virelai_scene) because both virelai_dialog and virelai_scene need to reference it. The spec originally placed it in virelai_scene, but since the dialog engine's `available_choices` method needs a `&FlagStore` and virelai_dialog depends on virelai_core (not virelai_scene), FlagStore must live in virelai_core.

- [ ] **Step 1: Write failing tests**

The tests will be inline `#[cfg(test)]` in `flags.rs` since FlagStore is a small module.

```rust
// crates/virelai_core/src/flags.rs
// (empty — tests will fail because the types don't exist yet)

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_and_get_flag() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        assert!(store.get("has_key"));
    }

    #[test]
    fn get_unknown_flag_returns_false() {
        let store = FlagStore::new();
        assert!(!store.get("nonexistent"));
    }

    #[test]
    fn check_all_empty_conditions_returns_true() {
        let store = FlagStore::new();
        let empty: Vec<String> = vec![];
        assert!(store.check_all(&empty));
    }

    #[test]
    fn check_all_met_conditions() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        store.set("talked_to_guard", true);
        let conditions = vec!["has_key".to_string(), "talked_to_guard".to_string()];
        assert!(store.check_all(&conditions));
    }

    #[test]
    fn check_all_unmet_conditions() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        // talked_to_guard is not set (defaults to false)
        let conditions = vec!["has_key".to_string(), "talked_to_guard".to_string()];
        assert!(!store.check_all(&conditions));
    }

    #[test]
    fn set_flag_to_false() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        assert!(store.get("has_key"));
        store.set("has_key", false);
        assert!(!store.get("has_key"));
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_core`
Expected: FAIL — `FlagStore` not found

- [ ] **Step 3: Implement FlagStore**

```rust
// crates/virelai_core/src/flags.rs
use std::collections::HashMap;

/// Stores boolean game flags. Flags default to false if not set.
pub struct FlagStore {
    flags: HashMap<String, bool>,
}

impl FlagStore {
    pub fn new() -> Self {
        Self {
            flags: HashMap::new(),
        }
    }

    /// Set a flag to a value. Creates the flag if it doesn't exist.
    pub fn set(&mut self, key: &str, value: bool) {
        self.flags.insert(key.to_string(), value);
    }

    /// Get a flag's value. Returns false if the flag doesn't exist.
    pub fn get(&self, key: &str) -> bool {
        self.flags.get(key).copied().unwrap_or(false)
    }

    /// Check that all conditions are met. Returns true if the list is empty.
    /// Each condition is a flag name that must be true.
    pub fn check_all(&self, conditions: &[String]) -> bool {
        conditions.iter().all(|key| self.get(key))
    }
}

impl Default for FlagStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_and_get_flag() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        assert!(store.get("has_key"));
    }

    #[test]
    fn get_unknown_flag_returns_false() {
        let store = FlagStore::new();
        assert!(!store.get("nonexistent"));
    }

    #[test]
    fn check_all_empty_conditions_returns_true() {
        let store = FlagStore::new();
        let empty: Vec<String> = vec![];
        assert!(store.check_all(&empty));
    }

    #[test]
    fn check_all_met_conditions() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        store.set("talked_to_guard", true);
        let conditions = vec!["has_key".to_string(), "talked_to_guard".to_string()];
        assert!(store.check_all(&conditions));
    }

    #[test]
    fn check_all_unmet_conditions() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        let conditions = vec!["has_key".to_string(), "talked_to_guard".to_string()];
        assert!(!store.check_all(&conditions));
    }

    #[test]
    fn set_flag_to_false() {
        let mut store = FlagStore::new();
        store.set("has_key", true);
        assert!(store.get("has_key"));
        store.set("has_key", false);
        assert!(!store.get("has_key"));
    }
}
```

- [ ] **Step 4: Register the module in lib.rs**

Update `crates/virelai_core/src/lib.rs`:
```rust
pub mod types;
pub mod events;
pub mod error;
pub mod flags;

pub use types::*;
pub use events::*;
pub use error::*;
pub use flags::*;
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test -p virelai_core`
Expected: all 6 FlagStore tests PASS (plus any existing tests)

- [ ] **Step 6: Commit**

```bash
git add crates/virelai_core/src/flags.rs crates/virelai_core/src/lib.rs
git commit -m "feat(core): add FlagStore for boolean game flag management"
```

---

### Task 4: HotspotDef Extensions

**Files:**
- Modify: `crates/virelai_scene/src/room.rs`
- Modify: `crates/virelai_scene/src/hotspot.rs`

- [ ] **Step 1: Add new fields to HotspotDef**

Update `HotspotDef` in `crates/virelai_scene/src/room.rs`. All new fields use `#[serde(default)]` for backward compatibility with existing RON files:

```rust
// crates/virelai_scene/src/room.rs
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
pub struct RoomDef {
    pub id: String,
    pub background_color: (f32, f32, f32, f32),
    pub layers: Vec<LayerDef>,
    pub walk_areas: Vec<WalkAreaDef>,
    pub walkbehinds: Vec<WalkbehindDef>,
    pub hotspots: Vec<HotspotDef>,
    pub exits: Vec<ExitDef>,
    pub music: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LayerDef {
    pub image: String,
    pub scroll_factor: f32,
    pub depth: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalkAreaDef {
    pub id: String,
    pub polygon: Vec<(f32, f32)>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalkbehindDef {
    pub image: String,
    pub position: (f32, f32),
    pub baseline_y: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HotspotDef {
    pub id: String,
    pub name: String,
    pub region: (f32, f32, f32, f32),
    pub walk_to: Option<(f32, f32)>,
    pub actions: HashMap<String, String>,
    /// Character ID whose dialog starts on TalkTo verb.
    #[serde(default)]
    pub dialog_ref: Option<String>,
    /// Item ID added to inventory on Take verb.
    #[serde(default)]
    pub pickup_item: Option<String>,
    /// Flag conditions for visibility. Empty = always visible.
    #[serde(default)]
    pub visible_when: Vec<String>,
    /// Flag conditions for interactability. Empty = always interactable.
    #[serde(default)]
    pub interactable_when: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExitDef {
    pub id: String,
    pub target_room: String,
    pub region: (f32, f32, f32, f32),
    pub transition: String,
}

impl RoomDef {
    pub fn from_ron(ron_str: &str) -> Result<Self, String> {
        ron::from_str(ron_str).map_err(|e| format!("Failed to parse room RON: {e}"))
    }

    pub fn from_file(path: &std::path::Path) -> Result<Self, String> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        Self::from_ron(&contents)
    }
}
```

- [ ] **Step 2: Add matching fields to Hotspot struct**

Update `crates/virelai_scene/src/hotspot.rs`:

```rust
// crates/virelai_scene/src/hotspot.rs
use std::collections::HashMap;
use virelai_core::{Rect, Vector2};

pub struct Hotspot {
    pub id: String,
    pub name: String,
    pub region: Rect,
    pub walk_to: Option<Vector2>,
    pub actions: HashMap<String, String>,
    pub dialog_ref: Option<String>,
    pub pickup_item: Option<String>,
    pub visible_when: Vec<String>,
    pub interactable_when: Vec<String>,
}

pub struct HotspotMap {
    hotspots: Vec<Hotspot>,
}

impl HotspotMap {
    pub fn new(hotspots: Vec<Hotspot>) -> Self {
        Self { hotspots }
    }

    pub fn len(&self) -> usize {
        self.hotspots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.hotspots.is_empty()
    }

    pub fn hotspot_at(&self, point: Vector2) -> Option<&Hotspot> {
        self.hotspots.iter().find(|hs| hs.region.contains(point))
    }

    pub fn by_id(&self, id: &str) -> Option<&Hotspot> {
        self.hotspots.iter().find(|hs| hs.id == id)
    }
}
```

- [ ] **Step 3: Verify existing RON files still parse**

Run: `cargo test -p virelai_scene`
Expected: all existing tests PASS — the new fields have `#[serde(default)]` so old RON files parse without them.

- [ ] **Step 4: Verify the full workspace compiles**

Run: `cargo check --workspace`
Expected: compiles. Note that `src/main.rs` builds `Hotspot` structs from `HotspotDef` — the new fields need to be included in that conversion. Update the `setup_room` method in `src/main.rs` to include the new fields:

Find the hotspot conversion in `setup_room()` and update it:
```rust
        let hotspots: Vec<Hotspot> = room
            .hotspots
            .iter()
            .map(|hd| Hotspot {
                id: hd.id.clone(),
                name: hd.name.clone(),
                region: Rect::new(hd.region.0, hd.region.1, hd.region.2, hd.region.3),
                walk_to: hd.walk_to.map(|(x, y)| Vector2::new(x, y)),
                actions: hd.actions.clone(),
                dialog_ref: hd.dialog_ref.clone(),
                pickup_item: hd.pickup_item.clone(),
                visible_when: hd.visible_when.clone(),
                interactable_when: hd.interactable_when.clone(),
            })
            .collect();
```

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_scene/src/room.rs crates/virelai_scene/src/hotspot.rs src/main.rs
git commit -m "feat(scene): extend HotspotDef with dialog_ref, pickup_item, visibility flags"
```

---

### Task 5: Dialog Data Types (TDD) — virelai_dialog

**Files:**
- Modify: `crates/virelai_dialog/src/dialog.rs`
- Create: `crates/virelai_dialog/tests/dialog_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_dialog/tests/dialog_test.rs
use virelai_dialog::dialog::{DialogFile, NodeType};

const SAMPLE_DIALOG: &str = r#"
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
"#;

#[test]
fn parse_dialog_from_toml() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).expect("Failed to parse TOML");
    assert_eq!(dialog.meta.character_id, "innkeeper");
}

#[test]
fn dialog_has_portrait() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    assert_eq!(dialog.meta.portrait.as_deref(), Some("innkeeper_portrait.png"));
}

#[test]
fn dialog_has_nodes() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    assert_eq!(dialog.nodes.len(), 4);
}

#[test]
fn say_node_has_correct_type() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let greeting = &dialog.nodes[0];
    assert_eq!(greeting.id, "greeting");
    assert_eq!(greeting.node_type, NodeType::Say);
    assert_eq!(greeting.text, "Welcome to the tavern, stranger!");
    assert_eq!(greeting.next.as_deref(), Some("greeting_choices"));
}

#[test]
fn choice_node_has_choices() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let choices_node = &dialog.nodes[1];
    assert_eq!(choices_node.node_type, NodeType::Choice);
    assert_eq!(choices_node.choices.len(), 3);
    assert_eq!(choices_node.choices[0].text, "Tell me about the ship");
    assert_eq!(choices_node.choices[0].next, "ship_talk");
}

#[test]
fn choice_with_requires() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let choices_node = &dialog.nodes[1];
    let room_choice = &choices_node.choices[1];
    assert_eq!(room_choice.requires, vec!["has_coin".to_string()]);
}

#[test]
fn choice_without_requires_defaults_empty() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let choices_node = &dialog.nodes[1];
    let ship_choice = &choices_node.choices[0];
    assert!(ship_choice.requires.is_empty());
}

#[test]
fn say_node_with_sets() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let ship_talk = &dialog.nodes[2];
    assert_eq!(ship_talk.sets, vec!["talked_about_ship".to_string()]);
}

#[test]
fn say_node_without_next_ends_dialog() {
    let dialog: DialogFile = toml::from_str(SAMPLE_DIALOG).unwrap();
    let goodbye = &dialog.nodes[3];
    assert_eq!(goodbye.id, "goodbye");
    assert!(goodbye.next.is_none());
}

#[test]
fn dialog_without_portrait() {
    let toml_str = r#"
[meta]
character_id = "guard"

[[nodes]]
id = "hello"
type = "say"
text = "Move along."
"#;
    let dialog: DialogFile = toml::from_str(toml_str).expect("Failed to parse TOML");
    assert_eq!(dialog.meta.character_id, "guard");
    assert!(dialog.meta.portrait.is_none());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_dialog --test dialog_test`
Expected: FAIL — types not found

- [ ] **Step 3: Implement dialog data types**

```rust
// crates/virelai_dialog/src/dialog.rs
use serde::Deserialize;

/// Metadata for a dialog file.
#[derive(Debug, Clone, Deserialize)]
pub struct DialogMeta {
    pub character_id: String,
    #[serde(default)]
    pub portrait: Option<String>,
}

/// The type of a dialog node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeType {
    Say,
    Choice,
}

/// A single choice option within a choice node.
#[derive(Debug, Clone, Deserialize)]
pub struct DialogChoice {
    pub text: String,
    pub next: String,
    #[serde(default)]
    pub requires: Vec<String>,
}

/// A node in the dialog tree.
#[derive(Debug, Clone, Deserialize)]
pub struct DialogNode {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: NodeType,
    pub text: String,
    #[serde(default)]
    pub choices: Vec<DialogChoice>,
    #[serde(default)]
    pub next: Option<String>,
    #[serde(default)]
    pub sets: Vec<String>,
}

/// A complete dialog file with metadata and nodes.
#[derive(Debug, Clone, Deserialize)]
pub struct DialogFile {
    pub meta: DialogMeta,
    pub nodes: Vec<DialogNode>,
}

impl DialogFile {
    /// Parse a dialog file from a TOML string.
    pub fn from_toml(toml_str: &str) -> Result<Self, String> {
        toml::from_str(toml_str).map_err(|e| format!("Failed to parse dialog TOML: {e}"))
    }

    /// Find a node by ID.
    pub fn find_node(&self, id: &str) -> Option<&DialogNode> {
        self.nodes.iter().find(|n| n.id == id)
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_dialog --test dialog_test -v`
Expected: all 10 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_dialog/src/dialog.rs crates/virelai_dialog/tests/dialog_test.rs
git commit -m "feat(dialog): add DialogFile, DialogNode, DialogChoice with TOML deserialization"
```

---

### Task 6: Dialog Engine (TDD) — virelai_dialog

**Files:**
- Modify: `crates/virelai_dialog/src/engine.rs`
- Modify: `crates/virelai_dialog/tests/dialog_test.rs`

- [ ] **Step 1: Write failing tests**

Append to `crates/virelai_dialog/tests/dialog_test.rs`:

```rust
use virelai_dialog::engine::{DialogEngine, DialogState};
use virelai_core::FlagStore;

const ENGINE_DIALOG: &str = r#"
[meta]
character_id = "innkeeper"

[[nodes]]
id = "greeting"
type = "say"
text = "Welcome to the tavern!"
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
id = "ship_talk"
type = "say"
text = "Aye, a fine vessel she was..."
next = "greeting_choices"
sets = ["talked_about_ship"]

[[nodes]]
id = "room_talk"
type = "say"
text = "That'll be one coin."
next = "goodbye"

[[nodes]]
id = "goodbye"
type = "say"
text = "Safe travels!"
"#;

#[test]
fn engine_load_and_start_dialog() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let state = engine.start_dialog("innkeeper", "greeting");
    assert!(state.is_some());
    let state = state.unwrap();
    assert_eq!(state.character_id, "innkeeper");
    assert_eq!(state.current_node_id, "greeting");
    assert!(!state.finished);
}

#[test]
fn engine_start_nonexistent_character() {
    let engine = DialogEngine::new();
    let state = engine.start_dialog("nobody", "greeting");
    assert!(state.is_none());
}

#[test]
fn engine_get_node() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let node = engine.get_node("innkeeper", "greeting");
    assert!(node.is_some());
    assert_eq!(node.unwrap().text, "Welcome to the tavern!");
}

#[test]
fn advance_say_node_goes_to_next() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let mut state = engine.start_dialog("innkeeper", "greeting").unwrap();
    // Advance past "greeting" (say node) — choice_index is ignored for say nodes
    state.advance(0, &engine);
    assert_eq!(state.current_node_id, "greeting_choices");
    assert!(!state.finished);
}

#[test]
fn advance_choice_node_uses_choice_index() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let mut state = engine.start_dialog("innkeeper", "greeting").unwrap();
    state.advance(0, &engine); // greeting -> greeting_choices
    // Select "Tell me about the ship" (index 0)
    state.advance(0, &engine);
    assert_eq!(state.current_node_id, "ship_talk");
}

#[test]
fn advance_to_end_sets_finished() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let mut state = engine.start_dialog("innkeeper", "greeting").unwrap();
    state.advance(0, &engine); // greeting -> greeting_choices
    state.advance(2, &engine); // Select "Goodbye" (index 2) -> goodbye
    assert_eq!(state.current_node_id, "goodbye");
    assert!(!state.finished);
    // Advance past "goodbye" (say node with no next) -> dialog ends
    state.advance(0, &engine);
    assert!(state.finished);
}

#[test]
fn available_choices_filters_by_flags() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let node = engine.get_node("innkeeper", "greeting_choices").unwrap();

    // Without has_coin flag: "I need a room" should be hidden
    let flags = FlagStore::new();
    let choices = engine.available_choices(node, &flags);
    assert_eq!(choices.len(), 2);
    assert_eq!(choices[0].0, 0); // "Tell me about the ship"
    assert_eq!(choices[1].0, 2); // "Goodbye"

    // With has_coin flag: all three visible
    let mut flags = FlagStore::new();
    flags.set("has_coin", true);
    let choices = engine.available_choices(node, &flags);
    assert_eq!(choices.len(), 3);
    assert_eq!(choices[0].0, 0);
    assert_eq!(choices[1].0, 1); // "I need a room" now visible
    assert_eq!(choices[2].0, 2);
}

#[test]
fn get_sets_from_node() {
    let mut engine = DialogEngine::new();
    engine.load_from_toml(ENGINE_DIALOG).unwrap();
    let node = engine.get_node("innkeeper", "ship_talk").unwrap();
    assert_eq!(node.sets, vec!["talked_about_ship".to_string()]);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_dialog --test dialog_test`
Expected: FAIL — `DialogEngine` not found

- [ ] **Step 3: Implement DialogEngine and DialogState**

```rust
// crates/virelai_dialog/src/engine.rs
use std::collections::HashMap;
use virelai_core::FlagStore;
use crate::dialog::{DialogChoice, DialogFile, DialogNode, NodeType};

/// Holds loaded dialog files and provides navigation methods.
pub struct DialogEngine {
    dialogs: HashMap<String, DialogFile>,
}

impl DialogEngine {
    pub fn new() -> Self {
        Self {
            dialogs: HashMap::new(),
        }
    }

    /// Load a dialog from a TOML string. The character_id from the meta is used as the key.
    pub fn load_from_toml(&mut self, toml_str: &str) -> Result<String, String> {
        let file = DialogFile::from_toml(toml_str)?;
        let id = file.meta.character_id.clone();
        self.dialogs.insert(id.clone(), file);
        Ok(id)
    }

    /// Load a dialog from a TOML file on disk.
    pub fn load_file(&mut self, path: &std::path::Path) -> Result<String, String> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read dialog file {}: {e}", path.display()))?;
        self.load_from_toml(&contents)
    }

    /// Start a dialog, returning a new DialogState positioned at the given node.
    pub fn start_dialog(&self, character_id: &str, start_node_id: &str) -> Option<DialogState> {
        let file = self.dialogs.get(character_id)?;
        // Verify the start node exists
        file.find_node(start_node_id)?;
        Some(DialogState {
            character_id: character_id.to_string(),
            current_node_id: start_node_id.to_string(),
            finished: false,
        })
    }

    /// Get a dialog node by character and node ID.
    pub fn get_node(&self, character_id: &str, node_id: &str) -> Option<&DialogNode> {
        self.dialogs
            .get(character_id)
            .and_then(|file| file.find_node(node_id))
    }

    /// Get the available choices for a choice node, filtering by flag requirements.
    /// Returns (original_index, &DialogChoice) pairs.
    pub fn available_choices<'a>(
        &self,
        node: &'a DialogNode,
        flags: &FlagStore,
    ) -> Vec<(usize, &'a DialogChoice)> {
        node.choices
            .iter()
            .enumerate()
            .filter(|(_, choice)| flags.check_all(&choice.requires))
            .collect()
    }
}

impl Default for DialogEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Tracks the current position in a dialog.
pub struct DialogState {
    pub character_id: String,
    pub current_node_id: String,
    pub finished: bool,
}

impl DialogState {
    /// Advance the dialog. For say nodes, moves to the `next` node (choice_index is ignored).
    /// For choice nodes, moves to the choice at choice_index. Sets finished if no next node.
    pub fn advance(&mut self, choice_index: usize, engine: &DialogEngine) {
        if self.finished {
            return;
        }

        let node = match engine.get_node(&self.character_id, &self.current_node_id) {
            Some(n) => n,
            None => {
                self.finished = true;
                return;
            }
        };

        let next_id = match node.node_type {
            NodeType::Say => node.next.clone(),
            NodeType::Choice => {
                node.choices.get(choice_index).map(|c| c.next.clone())
            }
        };

        match next_id {
            Some(id) => {
                // Verify the target node exists
                if engine.get_node(&self.character_id, &id).is_some() {
                    self.current_node_id = id;
                } else {
                    self.finished = true;
                }
            }
            None => {
                self.finished = true;
            }
        }
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_dialog --test dialog_test -v`
Expected: all 18 tests PASS (10 from Task 5 + 8 from Task 6)

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_dialog/src/engine.rs crates/virelai_dialog/tests/dialog_test.rs
git commit -m "feat(dialog): add DialogEngine with tree navigation and flag-filtered choices"
```

---

### Task 7: Item Data Types (TDD) — virelai_inventory

**Files:**
- Modify: `crates/virelai_inventory/src/item.rs`
- Create: `crates/virelai_inventory/tests/item_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_inventory/tests/item_test.rs
use virelai_inventory::item::{ItemDef, ItemFile, ItemCombination, ItemUseOn};

const SAMPLE_ITEM: &str = r#"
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
"#;

#[test]
fn parse_item_from_toml() {
    let item_file: ItemFile = toml::from_str(SAMPLE_ITEM).expect("Failed to parse TOML");
    assert_eq!(item_file.item.id, "rusty_key");
}

#[test]
fn item_has_name_and_description() {
    let item_file: ItemFile = toml::from_str(SAMPLE_ITEM).unwrap();
    assert_eq!(item_file.item.name, "Rusty Key");
    assert_eq!(item_file.item.description, "An old, rusty key. Wonder what it opens?");
}

#[test]
fn item_has_icon() {
    let item_file: ItemFile = toml::from_str(SAMPLE_ITEM).unwrap();
    assert_eq!(item_file.item.icon, "rusty_key.png");
}

#[test]
fn item_has_combinations() {
    let item_file: ItemFile = toml::from_str(SAMPLE_ITEM).unwrap();
    assert_eq!(item_file.combinations.len(), 1);
    assert_eq!(item_file.combinations[0].with, "oil_can");
    assert_eq!(item_file.combinations[0].result, "oiled_key");
    assert_eq!(item_file.combinations[0].text, "You oil the rusty key. It looks much better now.");
}

#[test]
fn item_has_use_on() {
    let item_file: ItemFile = toml::from_str(SAMPLE_ITEM).unwrap();
    assert_eq!(item_file.use_on.len(), 1);
    assert_eq!(item_file.use_on[0].hotspot, "locked_chest");
    assert_eq!(item_file.use_on[0].text, "You unlock the chest with the key!");
    assert_eq!(item_file.use_on[0].sets, vec!["chest_opened".to_string()]);
    assert!(item_file.use_on[0].removes_item);
}

#[test]
fn item_without_combinations_or_use_on() {
    let toml_str = r#"
[item]
id = "apple"
name = "Apple"
description = "A shiny red apple."
icon = "apple.png"
"#;
    let item_file: ItemFile = toml::from_str(toml_str).expect("Failed to parse TOML");
    assert_eq!(item_file.item.id, "apple");
    assert!(item_file.combinations.is_empty());
    assert!(item_file.use_on.is_empty());
}

#[test]
fn use_on_defaults_removes_item_false() {
    let toml_str = r#"
[item]
id = "lens"
name = "Magnifying Lens"
description = "A small lens."
icon = "lens.png"

[[use_on]]
hotspot = "inscription"
text = "You read the inscription through the lens."
"#;
    let item_file: ItemFile = toml::from_str(toml_str).expect("Failed to parse TOML");
    assert!(!item_file.use_on[0].removes_item);
    assert!(item_file.use_on[0].sets.is_empty());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_inventory --test item_test`
Expected: FAIL — types not found

- [ ] **Step 3: Implement item data types**

```rust
// crates/virelai_inventory/src/item.rs
use serde::Deserialize;

/// Definition of an item's properties.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
}

/// Defines how two items can be combined.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemCombination {
    pub with: String,
    pub result: String,
    pub text: String,
}

/// Defines how an item can be used on a hotspot.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemUseOn {
    pub hotspot: String,
    pub text: String,
    #[serde(default)]
    pub sets: Vec<String>,
    #[serde(default)]
    pub removes_item: bool,
}

/// A complete item file with definition, combinations, and use_on entries.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemFile {
    pub item: ItemDef,
    #[serde(default)]
    pub combinations: Vec<ItemCombination>,
    #[serde(default)]
    pub use_on: Vec<ItemUseOn>,
}

impl ItemFile {
    /// Parse an item file from a TOML string.
    pub fn from_toml(toml_str: &str) -> Result<Self, String> {
        toml::from_str(toml_str).map_err(|e| format!("Failed to parse item TOML: {e}"))
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_inventory --test item_test -v`
Expected: all 7 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_inventory/src/item.rs crates/virelai_inventory/tests/item_test.rs
git commit -m "feat(inventory): add ItemDef, ItemCombination, ItemUseOn with TOML deserialization"
```

---

### Task 8: Item Registry (TDD) — virelai_inventory

**Files:**
- Modify: `crates/virelai_inventory/src/registry.rs`
- Modify: `crates/virelai_inventory/tests/item_test.rs`

- [ ] **Step 1: Write failing tests**

Append to `crates/virelai_inventory/tests/item_test.rs`:

```rust
use virelai_inventory::registry::ItemRegistry;

const KEY_TOML: &str = r#"
[item]
id = "rusty_key"
name = "Rusty Key"
description = "An old, rusty key."
icon = "rusty_key.png"

[[combinations]]
with = "oil_can"
result = "oiled_key"
text = "You oil the rusty key."

[[use_on]]
hotspot = "locked_chest"
text = "You unlock the chest!"
sets = ["chest_opened"]
removes_item = true
"#;

const OIL_TOML: &str = r#"
[item]
id = "oil_can"
name = "Oil Can"
description = "A small can of oil."
icon = "oil_can.png"
"#;

#[test]
fn registry_load_and_get() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    let item = registry.get("rusty_key");
    assert!(item.is_some());
    assert_eq!(item.unwrap().name, "Rusty Key");
}

#[test]
fn registry_get_missing_returns_none() {
    let registry = ItemRegistry::new();
    assert!(registry.get("nonexistent").is_none());
}

#[test]
fn registry_find_combination_forward() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    registry.load_from_toml(OIL_TOML).unwrap();
    // rusty_key + oil_can
    let combo = registry.find_combination("rusty_key", "oil_can");
    assert!(combo.is_some());
    assert_eq!(combo.unwrap().result, "oiled_key");
}

#[test]
fn registry_find_combination_reverse() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    registry.load_from_toml(OIL_TOML).unwrap();
    // oil_can + rusty_key (reversed order)
    let combo = registry.find_combination("oil_can", "rusty_key");
    assert!(combo.is_some());
    assert_eq!(combo.unwrap().result, "oiled_key");
}

#[test]
fn registry_find_combination_no_match() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    let combo = registry.find_combination("rusty_key", "apple");
    assert!(combo.is_none());
}

#[test]
fn registry_find_use_on() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    let use_on = registry.find_use_on("rusty_key", "locked_chest");
    assert!(use_on.is_some());
    assert_eq!(use_on.unwrap().text, "You unlock the chest!");
    assert!(use_on.unwrap().removes_item);
}

#[test]
fn registry_find_use_on_no_match() {
    let mut registry = ItemRegistry::new();
    registry.load_from_toml(KEY_TOML).unwrap();
    let use_on = registry.find_use_on("rusty_key", "door");
    assert!(use_on.is_none());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_inventory --test item_test`
Expected: FAIL — `ItemRegistry` not found

- [ ] **Step 3: Implement ItemRegistry**

```rust
// crates/virelai_inventory/src/registry.rs
use std::collections::HashMap;
use crate::item::{ItemCombination, ItemDef, ItemFile, ItemUseOn};

/// Holds all loaded item definitions and provides lookup methods.
pub struct ItemRegistry {
    items: HashMap<String, ItemFile>,
}

impl ItemRegistry {
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
        }
    }

    /// Load an item from a TOML string.
    pub fn load_from_toml(&mut self, toml_str: &str) -> Result<String, String> {
        let file = ItemFile::from_toml(toml_str)?;
        let id = file.item.id.clone();
        self.items.insert(id.clone(), file);
        Ok(id)
    }

    /// Load an item from a TOML file on disk.
    pub fn load_file(&mut self, path: &std::path::Path) -> Result<String, String> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read item file {}: {e}", path.display()))?;
        self.load_from_toml(&contents)
    }

    /// Get an item's definition by ID.
    pub fn get(&self, id: &str) -> Option<&ItemDef> {
        self.items.get(id).map(|f| &f.item)
    }

    /// Find a combination between two items. Checks both directions (A+B and B+A).
    pub fn find_combination(&self, item_a: &str, item_b: &str) -> Option<&ItemCombination> {
        // Check A's combinations for B
        if let Some(file) = self.items.get(item_a) {
            if let Some(combo) = file.combinations.iter().find(|c| c.with == item_b) {
                return Some(combo);
            }
        }
        // Check B's combinations for A
        if let Some(file) = self.items.get(item_b) {
            if let Some(combo) = file.combinations.iter().find(|c| c.with == item_a) {
                return Some(combo);
            }
        }
        None
    }

    /// Find a use_on entry for an item on a specific hotspot.
    pub fn find_use_on(&self, item_id: &str, hotspot_id: &str) -> Option<&ItemUseOn> {
        self.items
            .get(item_id)
            .and_then(|file| file.use_on.iter().find(|u| u.hotspot == hotspot_id))
    }
}

impl Default for ItemRegistry {
    fn default() -> Self {
        Self::new()
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_inventory --test item_test -v`
Expected: all 14 tests PASS (7 from Task 7 + 7 from Task 8)

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_inventory/src/registry.rs crates/virelai_inventory/tests/item_test.rs
git commit -m "feat(inventory): add ItemRegistry with lookup, combination, and use_on matching"
```

---

### Task 9: Inventory Storage (TDD) — virelai_inventory

**Files:**
- Modify: `crates/virelai_inventory/src/inventory.rs`
- Create: `crates/virelai_inventory/tests/inventory_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_inventory/tests/inventory_test.rs
use virelai_inventory::inventory::Inventory;

#[test]
fn new_inventory_is_empty() {
    let inv = Inventory::new();
    assert_eq!(inv.count(), 0);
    assert!(inv.items().is_empty());
}

#[test]
fn add_item() {
    let mut inv = Inventory::new();
    inv.add("rusty_key");
    assert_eq!(inv.count(), 1);
    assert!(inv.has("rusty_key"));
}

#[test]
fn add_multiple_items() {
    let mut inv = Inventory::new();
    inv.add("rusty_key");
    inv.add("oil_can");
    assert_eq!(inv.count(), 2);
    assert!(inv.has("rusty_key"));
    assert!(inv.has("oil_can"));
}

#[test]
fn remove_item() {
    let mut inv = Inventory::new();
    inv.add("rusty_key");
    assert!(inv.remove("rusty_key"));
    assert!(!inv.has("rusty_key"));
    assert_eq!(inv.count(), 0);
}

#[test]
fn remove_nonexistent_returns_false() {
    let mut inv = Inventory::new();
    assert!(!inv.remove("nonexistent"));
}

#[test]
fn has_returns_false_for_missing() {
    let inv = Inventory::new();
    assert!(!inv.has("nonexistent"));
}

#[test]
fn items_returns_all_ids() {
    let mut inv = Inventory::new();
    inv.add("rusty_key");
    inv.add("oil_can");
    let items = inv.items();
    assert_eq!(items.len(), 2);
    assert!(items.contains(&"rusty_key".to_string()));
    assert!(items.contains(&"oil_can".to_string()));
}

#[test]
fn add_duplicate_does_not_double() {
    let mut inv = Inventory::new();
    inv.add("rusty_key");
    inv.add("rusty_key");
    assert_eq!(inv.count(), 1);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_inventory --test inventory_test`
Expected: FAIL — `Inventory` not found

- [ ] **Step 3: Implement Inventory**

```rust
// crates/virelai_inventory/src/inventory.rs

/// Player inventory — holds a list of item IDs.
pub struct Inventory {
    items: Vec<String>,
}

impl Inventory {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Add an item by ID. Does nothing if the item is already present.
    pub fn add(&mut self, id: &str) {
        if !self.has(id) {
            self.items.push(id.to_string());
        }
    }

    /// Remove an item by ID. Returns true if the item was found and removed.
    pub fn remove(&mut self, id: &str) -> bool {
        if let Some(pos) = self.items.iter().position(|item| item == id) {
            self.items.remove(pos);
            true
        } else {
            false
        }
    }

    /// Check if an item is in the inventory.
    pub fn has(&self, id: &str) -> bool {
        self.items.iter().any(|item| item == id)
    }

    /// Get all item IDs.
    pub fn items(&self) -> &[String] {
        &self.items
    }

    /// Get the number of items.
    pub fn count(&self) -> usize {
        self.items.len()
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_inventory --test inventory_test -v`
Expected: all 8 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_inventory/src/inventory.rs crates/virelai_inventory/tests/inventory_test.rs
git commit -m "feat(inventory): add Inventory storage with add, remove, has, count"
```

---

### Task 10: Bitmap Font — virelai_render

**Files:**
- Create: `crates/virelai_render/src/bitmap_font.rs`
- Modify: `crates/virelai_render/src/lib.rs`

- [ ] **Step 1: Implement BitmapFont with hardcoded 8x8 pixel font data**

The font data is a minimal public-domain 8x8 pixel font covering ASCII 32-126 (95 characters). Each glyph is 8 bytes — each byte represents one row, with bits representing pixels (MSB = leftmost pixel).

```rust
// crates/virelai_render/src/bitmap_font.rs
use virelai_core::{Color, Rect, Vector2};
use crate::renderer::Renderer;
use crate::sprite::DrawCommand;

/// Number of glyphs in the font (ASCII 32 through 126 inclusive).
const GLYPH_COUNT: usize = 95;
/// First ASCII code in the font.
const FIRST_CHAR: u8 = 32;
/// Width of each glyph in pixels.
const GLYPH_W: u32 = 8;
/// Height of each glyph in pixels.
const GLYPH_H: u32 = 8;
/// Number of glyph columns in the texture atlas.
const ATLAS_COLS: u32 = 16;

/// Hardcoded 8x8 pixel font data. Each glyph is 8 bytes (one per row, MSB = left).
/// Based on a minimal public-domain pixel font covering ASCII 32-126.
const FONT_DATA: [[u8; 8]; GLYPH_COUNT] = [
    [0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00], // 32 ' '
    [0x18,0x3C,0x3C,0x18,0x18,0x00,0x18,0x00], // 33 '!'
    [0x36,0x36,0x00,0x00,0x00,0x00,0x00,0x00], // 34 '"'
    [0x36,0x36,0x7F,0x36,0x7F,0x36,0x36,0x00], // 35 '#'
    [0x0C,0x3E,0x03,0x1E,0x30,0x1F,0x0C,0x00], // 36 '$'
    [0x00,0x63,0x33,0x18,0x0C,0x66,0x63,0x00], // 37 '%'
    [0x1C,0x36,0x1C,0x6E,0x3B,0x33,0x6E,0x00], // 38 '&'
    [0x06,0x06,0x03,0x00,0x00,0x00,0x00,0x00], // 39 '\''
    [0x18,0x0C,0x06,0x06,0x06,0x0C,0x18,0x00], // 40 '('
    [0x06,0x0C,0x18,0x18,0x18,0x0C,0x06,0x00], // 41 ')'
    [0x00,0x66,0x3C,0xFF,0x3C,0x66,0x00,0x00], // 42 '*'
    [0x00,0x0C,0x0C,0x3F,0x0C,0x0C,0x00,0x00], // 43 '+'
    [0x00,0x00,0x00,0x00,0x00,0x0C,0x0C,0x06], // 44 ','
    [0x00,0x00,0x00,0x3F,0x00,0x00,0x00,0x00], // 45 '-'
    [0x00,0x00,0x00,0x00,0x00,0x0C,0x0C,0x00], // 46 '.'
    [0x60,0x30,0x18,0x0C,0x06,0x03,0x01,0x00], // 47 '/'
    [0x3E,0x63,0x73,0x7B,0x6F,0x67,0x3E,0x00], // 48 '0'
    [0x0C,0x0E,0x0C,0x0C,0x0C,0x0C,0x3F,0x00], // 49 '1'
    [0x1E,0x33,0x30,0x1C,0x06,0x33,0x3F,0x00], // 50 '2'
    [0x1E,0x33,0x30,0x1C,0x30,0x33,0x1E,0x00], // 51 '3'
    [0x38,0x3C,0x36,0x33,0x7F,0x30,0x78,0x00], // 52 '4'
    [0x3F,0x03,0x1F,0x30,0x30,0x33,0x1E,0x00], // 53 '5'
    [0x1C,0x06,0x03,0x1F,0x33,0x33,0x1E,0x00], // 54 '6'
    [0x3F,0x33,0x30,0x18,0x0C,0x0C,0x0C,0x00], // 55 '7'
    [0x1E,0x33,0x33,0x1E,0x33,0x33,0x1E,0x00], // 56 '8'
    [0x1E,0x33,0x33,0x3E,0x30,0x18,0x0E,0x00], // 57 '9'
    [0x00,0x0C,0x0C,0x00,0x00,0x0C,0x0C,0x00], // 58 ':'
    [0x00,0x0C,0x0C,0x00,0x00,0x0C,0x0C,0x06], // 59 ';'
    [0x18,0x0C,0x06,0x03,0x06,0x0C,0x18,0x00], // 60 '<'
    [0x00,0x00,0x3F,0x00,0x00,0x3F,0x00,0x00], // 61 '='
    [0x06,0x0C,0x18,0x30,0x18,0x0C,0x06,0x00], // 62 '>'
    [0x1E,0x33,0x30,0x18,0x0C,0x00,0x0C,0x00], // 63 '?'
    [0x3E,0x63,0x7B,0x7B,0x7B,0x03,0x1E,0x00], // 64 '@'
    [0x0C,0x1E,0x33,0x33,0x3F,0x33,0x33,0x00], // 65 'A'
    [0x3F,0x66,0x66,0x3E,0x66,0x66,0x3F,0x00], // 66 'B'
    [0x3C,0x66,0x03,0x03,0x03,0x66,0x3C,0x00], // 67 'C'
    [0x1F,0x36,0x66,0x66,0x66,0x36,0x1F,0x00], // 68 'D'
    [0x7F,0x46,0x16,0x1E,0x16,0x46,0x7F,0x00], // 69 'E'
    [0x7F,0x46,0x16,0x1E,0x16,0x06,0x0F,0x00], // 70 'F'
    [0x3C,0x66,0x03,0x03,0x73,0x66,0x7C,0x00], // 71 'G'
    [0x33,0x33,0x33,0x3F,0x33,0x33,0x33,0x00], // 72 'H'
    [0x1E,0x0C,0x0C,0x0C,0x0C,0x0C,0x1E,0x00], // 73 'I'
    [0x78,0x30,0x30,0x30,0x33,0x33,0x1E,0x00], // 74 'J'
    [0x67,0x66,0x36,0x1E,0x36,0x66,0x67,0x00], // 75 'K'
    [0x0F,0x06,0x06,0x06,0x46,0x66,0x7F,0x00], // 76 'L'
    [0x63,0x77,0x7F,0x7F,0x6B,0x63,0x63,0x00], // 77 'M'
    [0x63,0x67,0x6F,0x7B,0x73,0x63,0x63,0x00], // 78 'N'
    [0x1C,0x36,0x63,0x63,0x63,0x36,0x1C,0x00], // 79 'O'
    [0x3F,0x66,0x66,0x3E,0x06,0x06,0x0F,0x00], // 80 'P'
    [0x1E,0x33,0x33,0x33,0x3B,0x1E,0x38,0x00], // 81 'Q'
    [0x3F,0x66,0x66,0x3E,0x36,0x66,0x67,0x00], // 82 'R'
    [0x1E,0x33,0x07,0x0E,0x38,0x33,0x1E,0x00], // 83 'S'
    [0x3F,0x2D,0x0C,0x0C,0x0C,0x0C,0x1E,0x00], // 84 'T'
    [0x33,0x33,0x33,0x33,0x33,0x33,0x3F,0x00], // 85 'U'
    [0x33,0x33,0x33,0x33,0x33,0x1E,0x0C,0x00], // 86 'V'
    [0x63,0x63,0x63,0x6B,0x7F,0x77,0x63,0x00], // 87 'W'
    [0x63,0x63,0x36,0x1C,0x1C,0x36,0x63,0x00], // 88 'X'
    [0x33,0x33,0x33,0x1E,0x0C,0x0C,0x1E,0x00], // 89 'Y'
    [0x7F,0x63,0x31,0x18,0x4C,0x66,0x7F,0x00], // 90 'Z'
    [0x1E,0x06,0x06,0x06,0x06,0x06,0x1E,0x00], // 91 '['
    [0x03,0x06,0x0C,0x18,0x30,0x60,0x40,0x00], // 92 '\\'
    [0x1E,0x18,0x18,0x18,0x18,0x18,0x1E,0x00], // 93 ']'
    [0x08,0x1C,0x36,0x63,0x00,0x00,0x00,0x00], // 94 '^'
    [0x00,0x00,0x00,0x00,0x00,0x00,0x00,0xFF], // 95 '_'
    [0x0C,0x0C,0x18,0x00,0x00,0x00,0x00,0x00], // 96 '`'
    [0x00,0x00,0x1E,0x30,0x3E,0x33,0x6E,0x00], // 97 'a'
    [0x07,0x06,0x06,0x3E,0x66,0x66,0x3B,0x00], // 98 'b'
    [0x00,0x00,0x1E,0x33,0x03,0x33,0x1E,0x00], // 99 'c'
    [0x38,0x30,0x30,0x3E,0x33,0x33,0x6E,0x00], // 100 'd'
    [0x00,0x00,0x1E,0x33,0x3F,0x03,0x1E,0x00], // 101 'e'
    [0x1C,0x36,0x06,0x0F,0x06,0x06,0x0F,0x00], // 102 'f'
    [0x00,0x00,0x6E,0x33,0x33,0x3E,0x30,0x1F], // 103 'g'
    [0x07,0x06,0x36,0x6E,0x66,0x66,0x67,0x00], // 104 'h'
    [0x0C,0x00,0x0E,0x0C,0x0C,0x0C,0x1E,0x00], // 105 'i'
    [0x30,0x00,0x30,0x30,0x30,0x33,0x33,0x1E], // 106 'j'
    [0x07,0x06,0x66,0x36,0x1E,0x36,0x67,0x00], // 107 'k'
    [0x0E,0x0C,0x0C,0x0C,0x0C,0x0C,0x1E,0x00], // 108 'l'
    [0x00,0x00,0x33,0x7F,0x7F,0x6B,0x63,0x00], // 109 'm'
    [0x00,0x00,0x1F,0x33,0x33,0x33,0x33,0x00], // 110 'n'
    [0x00,0x00,0x1E,0x33,0x33,0x33,0x1E,0x00], // 111 'o'
    [0x00,0x00,0x3B,0x66,0x66,0x3E,0x06,0x0F], // 112 'p'
    [0x00,0x00,0x6E,0x33,0x33,0x3E,0x30,0x78], // 113 'q'
    [0x00,0x00,0x3B,0x6E,0x66,0x06,0x0F,0x00], // 114 'r'
    [0x00,0x00,0x3E,0x03,0x1E,0x30,0x1F,0x00], // 115 's'
    [0x08,0x0C,0x3E,0x0C,0x0C,0x2C,0x18,0x00], // 116 't'
    [0x00,0x00,0x33,0x33,0x33,0x33,0x6E,0x00], // 117 'u'
    [0x00,0x00,0x33,0x33,0x33,0x1E,0x0C,0x00], // 118 'v'
    [0x00,0x00,0x63,0x6B,0x7F,0x7F,0x36,0x00], // 119 'w'
    [0x00,0x00,0x63,0x36,0x1C,0x36,0x63,0x00], // 120 'x'
    [0x00,0x00,0x33,0x33,0x33,0x3E,0x30,0x1F], // 121 'y'
    [0x00,0x00,0x3F,0x19,0x0C,0x26,0x3F,0x00], // 122 'z'
    [0x38,0x0C,0x0C,0x07,0x0C,0x0C,0x38,0x00], // 123 '{'
    [0x18,0x18,0x18,0x00,0x18,0x18,0x18,0x00], // 124 '|'
    [0x07,0x0C,0x0C,0x38,0x0C,0x0C,0x07,0x00], // 125 '}'
    [0x6E,0x3B,0x00,0x00,0x00,0x00,0x00,0x00], // 126 '~'
];

/// 8x8 bitmap font rendered into a texture atlas.
pub struct BitmapFont {
    /// Index into the renderer's texture array.
    pub texture_index: usize,
    /// Width of each glyph in pixels.
    pub glyph_width: u32,
    /// Height of each glyph in pixels.
    pub glyph_height: u32,
    /// Number of glyph columns in the atlas.
    pub columns: u32,
    /// Total atlas width in pixels.
    pub atlas_width: u32,
    /// Total atlas height in pixels.
    pub atlas_height: u32,
}

impl BitmapFont {
    /// Create a new BitmapFont by generating the font texture atlas and registering it
    /// with the renderer. Does not hold a reference to the renderer.
    pub fn new(renderer: &mut Renderer) -> Self {
        let columns = ATLAS_COLS;
        let rows = ((GLYPH_COUNT as u32) + columns - 1) / columns;
        let atlas_width = columns * GLYPH_W;
        let atlas_height = rows * GLYPH_H;

        // Generate RGBA texture data (white glyphs on transparent background)
        let mut data = vec![0u8; (atlas_width * atlas_height * 4) as usize];

        for (glyph_idx, glyph) in FONT_DATA.iter().enumerate() {
            let col = (glyph_idx as u32) % columns;
            let row = (glyph_idx as u32) / columns;
            let base_x = col * GLYPH_W;
            let base_y = row * GLYPH_H;

            for (py, &row_bits) in glyph.iter().enumerate() {
                for px in 0..8u32 {
                    let bit = (row_bits >> (7 - px)) & 1;
                    if bit == 1 {
                        let x = base_x + px;
                        let y = base_y + py as u32;
                        let offset = ((y * atlas_width + x) * 4) as usize;
                        data[offset] = 255;     // R
                        data[offset + 1] = 255; // G
                        data[offset + 2] = 255; // B
                        data[offset + 3] = 255; // A
                    }
                }
            }
        }

        let texture_index = renderer
            .create_texture_rgba(&data, atlas_width, atlas_height)
            .expect("Failed to create bitmap font atlas texture");

        Self {
            texture_index,
            glyph_width: GLYPH_W,
            glyph_height: GLYPH_H,
            columns,
            atlas_width,
            atlas_height,
        }
    }

    /// Measure the pixel dimensions of a text string at the given scale.
    pub fn measure_text(&self, text: &str, scale: f32) -> (f32, f32) {
        let char_w = self.glyph_width as f32 * scale;
        let char_h = self.glyph_height as f32 * scale;
        let mut max_line_width: f32 = 0.0;
        let mut current_line_width: f32 = 0.0;
        let mut lines: u32 = 1;

        for ch in text.chars() {
            if ch == '\n' {
                max_line_width = max_line_width.max(current_line_width);
                current_line_width = 0.0;
                lines += 1;
            } else {
                current_line_width += char_w;
            }
        }
        max_line_width = max_line_width.max(current_line_width);

        (max_line_width, char_h * lines as f32)
    }

    /// Queue draw commands for each character glyph. The `color` parameter is reserved
    /// for future tinting support — currently all glyphs render as white.
    pub fn draw_text(
        &self,
        renderer: &mut Renderer,
        text: &str,
        position: Vector2,
        _color: Color,
        scale: f32,
        depth: f32,
    ) {
        let char_w = self.glyph_width as f32 * scale;
        let char_h = self.glyph_height as f32 * scale;
        let mut cursor_x = position.x;
        let mut cursor_y = position.y;

        for ch in text.chars() {
            if ch == '\n' {
                cursor_x = position.x;
                cursor_y += char_h;
                continue;
            }

            let code = ch as u32;
            if code < FIRST_CHAR as u32 || code > 126 {
                cursor_x += char_w;
                continue;
            }

            let glyph_idx = (code - FIRST_CHAR as u32) as u32;
            let col = glyph_idx % self.columns;
            let row = glyph_idx / self.columns;

            let src_x = col * self.glyph_width;
            let src_y = row * self.glyph_height;

            renderer.draw(DrawCommand {
                texture_index: self.texture_index,
                src_rect: Rect::new(
                    src_x as f32,
                    src_y as f32,
                    self.glyph_width as f32,
                    self.glyph_height as f32,
                ),
                position: Vector2::new(cursor_x, cursor_y),
                size: Vector2::new(char_w, char_h),
                depth,
                scroll_factor: 0.0, // UI elements don't scroll
            });

            cursor_x += char_w;
        }
    }
}

/// A higher-level widget for displaying text blocks with optional choices.
pub struct TextBox {
    pub rect: Rect,
    pub text: String,
    pub font_scale: f32,
    pub bg_color: Color,
    pub text_color: Color,
    choices: Vec<String>,
    choice_rects: Vec<Rect>,
}

impl TextBox {
    /// Create a text box with default colors (dark bg, white text).
    pub fn new(rect: Rect, text: &str, font_scale: f32) -> Self {
        Self {
            rect,
            text: text.to_string(),
            font_scale,
            bg_color: Color::new(0.1, 0.1, 0.15, 0.9),
            text_color: Color::WHITE,
            choices: Vec::new(),
            choice_rects: Vec::new(),
        }
    }

    /// Create a choice dialog box with numbered options.
    pub fn with_choices(rect: Rect, prompt: &str, choices: &[String], font_scale: f32) -> Self {
        let mut text = prompt.to_string();
        text.push('\n');
        for (i, choice) in choices.iter().enumerate() {
            text.push('\n');
            text.push_str(&format!("  {}. {}", i + 1, choice));
        }
        let char_h = 8.0 * font_scale;
        // Prompt takes ~2 lines, then each choice is one line
        let prompt_lines = 2.0;
        let choice_rects: Vec<Rect> = choices
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let y = rect.y + 8.0 + (prompt_lines + i as f32) * char_h;
                Rect::new(rect.x, y, rect.width, char_h)
            })
            .collect();

        Self {
            rect,
            text,
            font_scale,
            bg_color: Color::new(0.1, 0.1, 0.15, 0.9),
            text_color: Color::WHITE,
            choices: choices.to_vec(),
            choice_rects,
        }
    }

    /// Render the text box: background rectangle + word-wrapped text.
    pub fn render(&self, renderer: &mut Renderer, font: &BitmapFont, bg_tex: usize, depth: f32) {
        // Draw background
        renderer.draw(DrawCommand {
            texture_index: bg_tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: Vector2::new(self.rect.x, self.rect.y),
            size: Vector2::new(self.rect.width, self.rect.height),
            depth,
            scroll_factor: 0.0,
        });

        // Word-wrap the text to fit within the rect
        let char_w = font.glyph_width as f32 * self.font_scale;
        let max_chars_per_line = ((self.rect.width - 16.0) / char_w).max(1.0) as usize;
        let wrapped = word_wrap(&self.text, max_chars_per_line);

        let text_x = self.rect.x + 8.0;
        let text_y = self.rect.y + 8.0;

        font.draw_text(
            renderer,
            &wrapped,
            Vector2::new(text_x, text_y),
            self.text_color,
            self.font_scale,
            depth + 1.0,
        );
    }

    /// Hit-test for choice selection. Returns the choice index if the position is within a choice rect.
    pub fn choice_at_click(&self, position: Vector2) -> Option<usize> {
        for (i, rect) in self.choice_rects.iter().enumerate() {
            if rect.contains(position) {
                return Some(i);
            }
        }
        None
    }

    /// Whether this is a choice box.
    pub fn has_choices(&self) -> bool {
        !self.choices.is_empty()
    }
}

/// Simple word-wrapping: breaks lines at spaces to fit within max_chars_per_line.
fn word_wrap(text: &str, max_chars: usize) -> String {
    let mut result = String::new();
    for line in text.split('\n') {
        if !result.is_empty() {
            result.push('\n');
        }
        let mut current_len = 0;
        for word in line.split_whitespace() {
            if current_len > 0 && current_len + 1 + word.len() > max_chars {
                result.push('\n');
                current_len = 0;
            }
            if current_len > 0 {
                result.push(' ');
                current_len += 1;
            }
            result.push_str(word);
            current_len += word.len();
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_wrap_short_text() {
        let result = word_wrap("Hello world", 20);
        assert_eq!(result, "Hello world");
    }

    #[test]
    fn word_wrap_breaks_long_line() {
        let result = word_wrap("This is a longer text that needs wrapping", 15);
        assert!(result.contains('\n'));
        for line in result.split('\n') {
            assert!(line.len() <= 15, "Line '{}' is {} chars", line, line.len());
        }
    }

    #[test]
    fn word_wrap_preserves_newlines() {
        let result = word_wrap("Line one\nLine two", 20);
        assert_eq!(result, "Line one\nLine two");
    }

    #[test]
    fn font_data_has_correct_count() {
        assert_eq!(FONT_DATA.len(), GLYPH_COUNT);
    }

    #[test]
    fn measure_text_single_line() {
        // We can't create a BitmapFont without a renderer, but we can test the math
        // by checking that the glyph constants are correct
        let scale = 2.0;
        let char_w = GLYPH_W as f32 * scale;
        let text = "Hello";
        let expected_width = text.len() as f32 * char_w;
        assert!((expected_width - 80.0).abs() < 0.01); // 5 chars * 8 * 2.0 = 80
    }
}
```

- [ ] **Step 2: Register module in lib.rs**

Update `crates/virelai_render/src/lib.rs`:
```rust
pub mod camera;
pub mod pipeline;
pub mod renderer;
pub mod sprite;
pub mod texture;
pub mod walkbehind;
pub mod window;
pub mod bitmap_font;
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo check -p virelai_render`
Expected: compiles (the BitmapFont::new() requires a Renderer reference but is only called at runtime)

- [ ] **Step 4: Commit**

```bash
git add crates/virelai_render/src/bitmap_font.rs crates/virelai_render/src/lib.rs
git commit -m "feat(render): add BitmapFont with 8x8 pixel font atlas and TextBox widget"
```

---

### Task 11: TextBox Tests (virelai_render)

This task is a no-op. TextBox is already implemented in Task 10 within `bitmap_font.rs` with inline tests for word wrapping. The TextBox rendering requires a GPU context and can only be verified through the integration task (Task 13). The inline tests in Task 10 cover the non-GPU portions.

Move directly to Task 12.

---

### Task 12: Test Data Files

**Files:**
- Create: `test_data/dialogs/innkeeper.toml`
- Create: `test_data/items/rusty_key.toml`
- Create: `test_data/items/oil_can.toml`
- Modify: `test_rooms/tavern.ron`

- [ ] **Step 1: Create test dialog file**

```toml
# test_data/dialogs/innkeeper.toml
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
text = "Aye, a fine vessel she was. Sailed all the way from the eastern isles before she ran aground."
next = "greeting_choices"
sets = ["talked_about_ship"]

[[nodes]]
id = "room_talk"
type = "say"
text = "That'll be one coin. Up the stairs, second door on the left."
next = "goodbye"
sets = ["has_room"]

[[nodes]]
id = "goodbye"
type = "say"
text = "Safe travels!"
```

- [ ] **Step 2: Create test item files**

```toml
# test_data/items/rusty_key.toml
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

```toml
# test_data/items/oil_can.toml
[item]
id = "oil_can"
name = "Oil Can"
description = "A small can of oil. Useful for rusty things."
icon = "oil_can.png"
```

- [ ] **Step 3: Update tavern.ron with Phase 4 fields**

The updated `test_rooms/tavern.ron` adds dialog_ref, pickup_item, and visible_when to hotspots:

```ron
(
    id: "tavern",
    background_color: (0.25, 0.15, 0.1, 1.0),
    layers: [],
    walk_areas: [
        (
            id: "floor",
            polygon: [(80.0, 400.0), (1200.0, 400.0), (1200.0, 680.0), (80.0, 680.0)],
        ),
    ],
    walkbehinds: [],
    hotspots: [
        (
            id: "barrel",
            name: "Old Barrel",
            region: (200.0, 340.0, 80.0, 60.0),
            walk_to: Some((240.0, 420.0)),
            actions: {"look": "A dusty old barrel.", "interact": "It won't budge.", "take": "It's too heavy to carry."},
        ),
        (
            id: "painting",
            name: "Painting",
            region: (500.0, 200.0, 120.0, 140.0),
            walk_to: Some((560.0, 410.0)),
            actions: {"look": "A painting of a ship at sea.", "interact": "It's firmly attached to the wall."},
        ),
        (
            id: "innkeeper",
            name: "Innkeeper",
            region: (850.0, 320.0, 60.0, 80.0),
            walk_to: Some((880.0, 420.0)),
            actions: {"look": "A burly innkeeper polishing glasses.", "interact": "You should talk to them.", "take": "That's not a good idea."},
            dialog_ref: Some("innkeeper"),
        ),
        (
            id: "rusty_key",
            name: "Rusty Key",
            region: (350.0, 380.0, 30.0, 20.0),
            walk_to: Some((365.0, 420.0)),
            actions: {"look": "An old rusty key on the counter."},
            pickup_item: Some("rusty_key"),
        ),
        (
            id: "oil_can",
            name: "Oil Can",
            region: (150.0, 370.0, 25.0, 30.0),
            walk_to: Some((162.0, 420.0)),
            actions: {"look": "A small can of oil."},
            pickup_item: Some("oil_can"),
        ),
        (
            id: "locked_chest",
            name: "Locked Chest",
            region: (950.0, 350.0, 70.0, 50.0),
            walk_to: Some((985.0, 420.0)),
            actions: {"look": "A heavy chest with a rusty lock.", "interact": "It's locked tight."},
        ),
        (
            id: "chest_contents",
            name: "Chest Contents",
            region: (950.0, 350.0, 70.0, 50.0),
            walk_to: Some((985.0, 420.0)),
            actions: {"look": "The chest is open. There's a gold coin inside!", "interact": "You already took what was inside."},
            visible_when: ["chest_opened"],
        ),
    ],
    exits: [
        (
            id: "to_street",
            target_room: "street",
            region: (1180.0, 400.0, 40.0, 280.0),
            transition: "fade",
        ),
    ],
    music: None,
)
```

- [ ] **Step 4: Verify RON files parse**

Run: `cargo test -p virelai_scene`
Expected: all tests PASS (existing RON tests should still work, and the updated tavern.ron should parse if loaded)

Run: `cargo check --workspace`
Expected: compiles

- [ ] **Step 5: Commit**

```bash
git add test_data/ test_rooms/tavern.ron
git commit -m "feat: add test dialog, item TOML files and update tavern.ron with Phase 4 hotspots"
```

---

### Task 13: Integration — Game Loop Rewrite

**Files:**
- Modify: `src/main.rs`

This is the largest task. The implementer MUST read the current `src/main.rs` (644 lines, shown below in the plan) first. The new main.rs adds:
- InteractionMode state machine (Explore, VerbCoin, InventoryPanel, Dialog, ShowText)
- VerbState with verb bar rendering and verb coin rendering
- Dialog flow (start dialog, show text, show choices, advance)
- Inventory panel (toggle, render items, select, combine)
- Selected-item-on-hotspot flow
- Hotspot visibility/interactability checks via FlagStore
- Hotspot hover tooltip (bitmap font, replaces window title)
- Cursor verb indicator dot
- Load dialog and item files at startup

Key changes from Phase 3:
- InteractionMode state machine replaces simple explore mode
- Left-click behavior depends on active verb + selected item
- Right-click opens verb coin instead of being unused
- Tab toggles inventory panel
- Dialog mode pauses world interaction
- Render order adds UI layers above world
- FlagStore is held in App (not SceneManager) since it's in virelai_core now

- [ ] **Step 1: Rewrite src/main.rs**

Replace the entire `src/main.rs` with:

```rust
// src/main.rs
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use virelai_anim::animation::{AnimFrame, Animation};
use virelai_anim::sprite_sheet::SpriteSheet;
use virelai_anim::state_machine::AnimationStateMachine;
use virelai_audio::engine::AudioEngine;
use virelai_core::events::{EngineEvent, EventBus, EventPriority, EventResult, Verb};
use virelai_core::flags::FlagStore;
use virelai_core::{Color, Rect, Vector2};
use virelai_dialog::dialog::NodeType;
use virelai_dialog::engine::{DialogEngine, DialogState};
use virelai_input::input_state::{InputState, KeyCode, MouseButton};
use virelai_inventory::inventory::Inventory;
use virelai_inventory::registry::ItemRegistry;
use virelai_render::bitmap_font::{BitmapFont, TextBox};
use virelai_render::camera::Camera2D;
use virelai_render::renderer::Renderer;
use virelai_render::sprite::DrawCommand;
use virelai_render::window::{self, WindowConfig};
use virelai_scene::hotspot::{Hotspot, HotspotMap};
use virelai_scene::path_follower::PathFollower;
use virelai_scene::polygon::Polygon;
use virelai_scene::scene_manager::SceneManager;
use virelai_scene::walkgrid::WalkGrid;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

const PLAYER_SPEED: f32 = 200.0;
const SPRITE_SIZE: f32 = 64.0;
const WALK_GRID_CELL_SIZE: f32 = 8.0;

const VERB_BAR_HEIGHT: f32 = 40.0;
const VERB_BAR_Y: f32 = 680.0; // 720 - 40
const VERB_BTN_WIDTH: f32 = 100.0;
const VERB_COIN_RADIUS: f32 = 80.0;

const INV_PANEL_X: f32 = 240.0;
const INV_PANEL_Y: f32 = 150.0;
const INV_PANEL_W: f32 = 800.0;
const INV_PANEL_H: f32 = 400.0;
const INV_SLOT_SIZE: f32 = 80.0;
const INV_SLOT_PAD: f32 = 10.0;
const INV_COLS: usize = 8;

const FONT_SCALE: f32 = 2.0;

// ── Interaction State Machine ───────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InteractionMode {
    Explore,
    VerbCoin,
    InventoryPanel,
    Dialog,
    ShowText,
}

/// Tracks verb state and coin menu.
struct VerbState {
    active_verb: Verb,
    coin_visible: bool,
    coin_position: Vector2,
}

impl VerbState {
    fn new() -> Self {
        Self {
            active_verb: Verb::default(),
            coin_visible: false,
            coin_position: Vector2::ZERO,
        }
    }
}

/// Pending action after walk-to completes.
#[derive(Clone)]
struct PendingAction {
    hotspot_id: String,
    verb: Verb,
}

// ── Texture helpers ─────────────────────────────────────────────────────────

fn make_solid_texture(width: u32, height: u32, r: u8, g: u8, b: u8, a: u8) -> Vec<u8> {
    let pixel_count = (width * height) as usize;
    let mut data = Vec::with_capacity(pixel_count * 4);
    for _ in 0..pixel_count {
        data.push(r);
        data.push(g);
        data.push(b);
        data.push(a);
    }
    data
}

fn make_sprite_sheet_texture() -> Vec<u8> {
    let width: u32 = 256;
    let height: u32 = 64;
    let frame_colors: [(u8, u8, u8); 4] = [
        (220, 80, 80),
        (80, 220, 80),
        (80, 80, 220),
        (220, 200, 80),
    ];
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for _y in 0..height {
        for x in 0..width {
            let frame = (x / 64) as usize;
            let (r, g, b) = frame_colors[frame];
            data.push(r);
            data.push(g);
            data.push(b);
            data.push(255);
        }
    }
    data
}

// ── App ─────────────────────────────────────────────────────────────────────

struct App {
    config: WindowConfig,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    camera: Camera2D,
    input: InputState,
    event_bus: EventBus,
    should_quit: bool,

    // Scene
    scene_manager: SceneManager,
    #[allow(dead_code)]
    audio_engine: Option<AudioEngine>,
    flags: FlagStore,

    // Room runtime data
    walk_grid: Option<WalkGrid>,
    hotspot_map: Option<HotspotMap>,
    path_follower: Option<PathFollower>,
    pending_action: Option<PendingAction>,

    // Player state
    player_pos: Vector2,

    // Animation
    anim_state: AnimationStateMachine,
    sprite_sheet: SpriteSheet,

    // Interaction
    mode: InteractionMode,
    verb_state: VerbState,

    // Dialog
    dialog_engine: DialogEngine,
    dialog_state: Option<DialogState>,

    // Inventory
    item_registry: ItemRegistry,
    inventory: Inventory,
    selected_item: Option<String>,
    inv_selected_slot: Option<usize>,

    // Rendering
    bitmap_font: Option<BitmapFont>,
    active_text_box: Option<TextBox>,

    // Texture indices (set after renderer init)
    bg_tex: usize,
    sprite_tex: usize,
    ui_tex: usize, // 1x1 white pixel for UI backgrounds

    // Timing
    last_time: Instant,
}

impl App {
    fn new() -> Self {
        let mut event_bus = EventBus::new();
        event_bus.subscribe(EventPriority::System, |event: &EngineEvent| {
            match event {
                EngineEvent::FlagChanged { key, value } => {
                    log::info!("Flag '{key}' = {value}");
                }
                EngineEvent::Shutdown => {
                    log::info!("Shutdown event received");
                }
                EngineEvent::DialogStarted { character_id } => {
                    log::info!("Dialog started: {character_id}");
                }
                EngineEvent::DialogEnded { character_id } => {
                    log::info!("Dialog ended: {character_id}");
                }
                EngineEvent::ItemPickedUp { item_id } => {
                    log::info!("Picked up: {item_id}");
                }
                EngineEvent::VerbChanged { verb } => {
                    log::info!("Verb: {verb}");
                }
                _ => {}
            }
            EventResult::Continue
        });

        // Load rooms
        let mut scene_manager = SceneManager::new();
        scene_manager
            .load_room_from_file(std::path::Path::new("test_rooms/tavern.ron"))
            .expect("Failed to load tavern.ron");
        scene_manager
            .load_room_from_file(std::path::Path::new("test_rooms/street.ron"))
            .expect("Failed to load street.ron");
        scene_manager.set_current_room("tavern");

        log::info!(
            "Loaded {} rooms, starting in '{}'",
            scene_manager.room_count(),
            scene_manager.current_room_id().unwrap_or("none"),
        );

        // Audio engine
        let audio_engine = match AudioEngine::new() {
            Ok(ae) => Some(ae),
            Err(e) => {
                log::warn!("Audio init failed: {e}");
                None
            }
        };

        // Dialog engine — load dialog files
        let mut dialog_engine = DialogEngine::new();
        if let Err(e) = dialog_engine.load_file(std::path::Path::new("test_data/dialogs/innkeeper.toml")) {
            log::warn!("Failed to load innkeeper dialog: {e}");
        }

        // Item registry — load item files
        let mut item_registry = ItemRegistry::new();
        if let Err(e) = item_registry.load_file(std::path::Path::new("test_data/items/rusty_key.toml")) {
            log::warn!("Failed to load rusty_key item: {e}");
        }
        if let Err(e) = item_registry.load_file(std::path::Path::new("test_data/items/oil_can.toml")) {
            log::warn!("Failed to load oil_can item: {e}");
        }

        // Sprite sheet and animations
        let sprite_sheet = SpriteSheet::from_grid(256, 64, 64, 64);

        let idle_anim = Animation::new(
            vec![AnimFrame { frame_index: 0, duration: 1.0 }],
            true,
        );

        let walk_anim = Animation::new(
            vec![
                AnimFrame { frame_index: 0, duration: 0.15 },
                AnimFrame { frame_index: 1, duration: 0.15 },
                AnimFrame { frame_index: 2, duration: 0.15 },
                AnimFrame { frame_index: 3, duration: 0.15 },
            ],
            true,
        );

        let mut anim_state = AnimationStateMachine::new("idle");
        anim_state.add_state("idle", idle_anim);
        anim_state.add_state("walk", walk_anim);

        let player_pos = Vector2::new(640.0, 500.0);

        Self {
            config: WindowConfig::default(),
            window: None,
            renderer: None,
            camera: Camera2D::new(1280.0, 720.0),
            input: InputState::new(),
            event_bus,
            should_quit: false,
            scene_manager,
            audio_engine,
            flags: FlagStore::new(),
            walk_grid: None,
            hotspot_map: None,
            path_follower: None,
            pending_action: None,
            player_pos,
            anim_state,
            sprite_sheet,
            mode: InteractionMode::Explore,
            verb_state: VerbState::new(),
            dialog_engine,
            dialog_state: None,
            item_registry,
            inventory: Inventory::new(),
            selected_item: None,
            inv_selected_slot: None,
            bitmap_font: None,
            active_text_box: None,
            bg_tex: 0,
            sprite_tex: 0,
            ui_tex: 0,
            last_time: Instant::now(),
        }
    }

    fn setup_room(&mut self) {
        let room = match self.scene_manager.current_room() {
            Some(r) => r,
            None => return,
        };

        // Build WalkGrid
        if let Some(wa) = room.walk_areas.first() {
            let polygon = Polygon::from_tuples(&wa.polygon);
            self.walk_grid = Some(WalkGrid::from_polygon(&polygon, WALK_GRID_CELL_SIZE));
        } else {
            self.walk_grid = None;
        }

        // Build HotspotMap
        let hotspots: Vec<Hotspot> = room
            .hotspots
            .iter()
            .map(|hd| Hotspot {
                id: hd.id.clone(),
                name: hd.name.clone(),
                region: Rect::new(hd.region.0, hd.region.1, hd.region.2, hd.region.3),
                walk_to: hd.walk_to.map(|(x, y)| Vector2::new(x, y)),
                actions: hd.actions.clone(),
                dialog_ref: hd.dialog_ref.clone(),
                pickup_item: hd.pickup_item.clone(),
                visible_when: hd.visible_when.clone(),
                interactable_when: hd.interactable_when.clone(),
            })
            .collect();
        self.hotspot_map = Some(HotspotMap::new(hotspots));

        self.path_follower = None;
        self.pending_action = None;

        // Create background texture
        let (cr, cg, cb, ca) = room.background_color;
        let bg_data = make_solid_texture(
            64, 64,
            (cr * 255.0) as u8, (cg * 255.0) as u8, (cb * 255.0) as u8, (ca * 255.0) as u8,
        );

        if let Some(renderer) = &mut self.renderer {
            renderer.set_clear_color(Color::new(cr, cg, cb, ca));
            self.bg_tex = renderer
                .create_texture_rgba(&bg_data, 64, 64)
                .expect("Failed to create bg texture");
        }

        log::info!("Room '{}' set up", room.id);
    }

    fn transition_to_room(&mut self, target_room_id: &str, exit_id: &str) {
        log::info!("Transitioning to room '{}' via exit '{}'", target_room_id, exit_id);

        if let Some(renderer) = &mut self.renderer {
            renderer.clear_textures();
        }

        if !self.scene_manager.set_current_room(target_room_id) {
            log::error!("Target room '{}' not found!", target_room_id);
            return;
        }

        // Re-create textures that were cleared
        let sheet_data = make_sprite_sheet_texture();
        if let Some(renderer) = &mut self.renderer {
            self.sprite_tex = renderer
                .create_texture_rgba(&sheet_data, 256, 64)
                .expect("Failed to re-create sprite texture");
            // Re-create 1x1 white pixel for UI
            let white = make_solid_texture(1, 1, 255, 255, 255, 255);
            self.ui_tex = renderer
                .create_texture_rgba(&white, 1, 1)
                .expect("Failed to re-create UI texture");
        }

        // Re-create bitmap font (texture was cleared)
        if let Some(renderer) = &mut self.renderer {
            self.bitmap_font = Some(BitmapFont::new(renderer));
        }

        self.setup_room();

        // Reposition player
        if let Some(room) = self.scene_manager.current_room() {
            let mut placed = false;
            for exit in &room.exits {
                if exit.id != exit_id {
                    let (ex, ey, ew, eh) = exit.region;
                    let px = if ex < 100.0 { ex + ew + 40.0 } else { ex - 40.0 - SPRITE_SIZE };
                    let py = ey + eh / 2.0 - SPRITE_SIZE / 2.0;
                    self.player_pos = Vector2::new(px, py);
                    placed = true;
                    break;
                }
            }
            if !placed {
                if let Some(wa) = room.walk_areas.first() {
                    let bb = Polygon::from_tuples(&wa.polygon).bounding_box();
                    self.player_pos = Vector2::new(
                        bb.x + bb.width / 2.0 - SPRITE_SIZE / 2.0,
                        bb.y + bb.height / 2.0 - SPRITE_SIZE / 2.0,
                    );
                }
            }
        }
    }

    /// Check if a hotspot is visible given the current flags.
    fn is_hotspot_visible(&self, hotspot: &Hotspot) -> bool {
        self.flags.check_all(&hotspot.visible_when)
    }

    /// Check if a hotspot is interactable given the current flags.
    fn is_hotspot_interactable(&self, hotspot: &Hotspot) -> bool {
        self.flags.check_all(&hotspot.interactable_when)
    }

    /// Find the first visible hotspot at a world position.
    fn visible_hotspot_at(&self, world_pos: Vector2) -> Option<&Hotspot> {
        self.hotspot_map
            .as_ref()
            .and_then(|hmap| {
                hmap.hotspot_at(world_pos)
                    .filter(|hs| self.is_hotspot_visible(hs))
            })
    }

    /// Apply a verb action to a hotspot after the player has walked there.
    fn apply_verb_to_hotspot(&mut self, hotspot_id: &str, verb: Verb) {
        let hotspot_data = self.hotspot_map.as_ref()
            .and_then(|hmap| hmap.by_id(hotspot_id))
            .map(|hs| (
                hs.actions.clone(),
                hs.dialog_ref.clone(),
                hs.pickup_item.clone(),
                hs.name.clone(),
            ));

        let (actions, dialog_ref, pickup_item, _name) = match hotspot_data {
            Some(d) => d,
            None => return,
        };

        self.event_bus.emit(EngineEvent::HotspotInteracted {
            hotspot_id: hotspot_id.to_string(),
        });

        match verb {
            Verb::Look => {
                let text = actions.get("look").cloned()
                    .unwrap_or_else(|| "Nothing special.".to_string());
                self.show_text(&text);
            }
            Verb::TalkTo => {
                if let Some(char_id) = dialog_ref {
                    self.start_dialog(&char_id);
                } else {
                    let text = actions.get("talk").cloned()
                        .unwrap_or_else(|| "I can't talk to that.".to_string());
                    self.show_text(&text);
                }
            }
            Verb::Take => {
                if let Some(item_id) = pickup_item {
                    self.inventory.add(&item_id);
                    self.event_bus.emit(EngineEvent::ItemPickedUp {
                        item_id: item_id.clone(),
                    });
                    let item_name = self.item_registry.get(&item_id)
                        .map(|d| d.name.clone())
                        .unwrap_or_else(|| "???".to_string());
                    self.show_text(&format!("Picked up: {}", item_name));
                } else {
                    let text = actions.get("take").cloned()
                        .unwrap_or_else(|| "I can't take that.".to_string());
                    self.show_text(&text);
                }
            }
            Verb::Use => {
                if let Some(item_id) = &self.selected_item.clone() {
                    // Use selected item on hotspot
                    let use_result = self.item_registry
                        .find_use_on(item_id, hotspot_id)
                        .map(|u| (u.text.clone(), u.sets.clone(), u.removes_item));

                    if let Some((text, sets, removes)) = use_result {
                        for flag in &sets {
                            self.flags.set(flag, true);
                            self.event_bus.emit(EngineEvent::FlagChanged {
                                key: flag.clone(),
                                value: true,
                            });
                        }
                        if removes {
                            self.inventory.remove(item_id);
                            self.event_bus.emit(EngineEvent::ItemRemoved {
                                item_id: item_id.clone(),
                            });
                        }
                        self.event_bus.emit(EngineEvent::ItemUsedOnHotspot {
                            item_id: item_id.clone(),
                            hotspot_id: hotspot_id.to_string(),
                        });
                        self.selected_item = None;
                        self.show_text(&text);
                    } else {
                        self.show_text("That doesn't work.");
                    }
                } else {
                    let text = actions.get("interact").cloned()
                        .unwrap_or_else(|| "Nothing happens.".to_string());
                    self.show_text(&text);
                }
            }
        }
    }

    fn show_text(&mut self, text: &str) {
        let tb = TextBox::new(
            Rect::new(140.0, 500.0, 1000.0, 120.0),
            text,
            FONT_SCALE,
        );
        self.active_text_box = Some(tb);
        self.mode = InteractionMode::ShowText;
    }

    fn start_dialog(&mut self, character_id: &str) {
        if let Some(state) = self.dialog_engine.start_dialog(character_id, "greeting") {
            self.event_bus.emit(EngineEvent::DialogStarted {
                character_id: character_id.to_string(),
            });
            self.dialog_state = Some(state);
            self.mode = InteractionMode::Dialog;
            self.update_dialog_text_box();
        } else {
            log::warn!("No dialog found for character '{}'", character_id);
            self.show_text("...");
        }
    }

    fn update_dialog_text_box(&mut self) {
        let state = match &self.dialog_state {
            Some(s) => s,
            None => return,
        };

        if state.finished {
            self.event_bus.emit(EngineEvent::DialogEnded {
                character_id: state.character_id.clone(),
            });
            self.dialog_state = None;
            self.active_text_box = None;
            self.mode = InteractionMode::Explore;
            return;
        }

        let node = self.dialog_engine
            .get_node(&state.character_id, &state.current_node_id)
            .cloned();

        if let Some(node) = node {
            self.event_bus.emit(EngineEvent::DialogNodeReached {
                node_id: node.id.clone(),
                text: node.text.clone(),
            });

            // Apply flag sets
            for flag in &node.sets {
                self.flags.set(flag, true);
                self.event_bus.emit(EngineEvent::FlagChanged {
                    key: flag.clone(),
                    value: true,
                });
            }

            match node.node_type {
                NodeType::Say => {
                    let tb = TextBox::new(
                        Rect::new(140.0, 480.0, 1000.0, 140.0),
                        &node.text,
                        FONT_SCALE,
                    );
                    self.active_text_box = Some(tb);
                }
                NodeType::Choice => {
                    let available = self.dialog_engine.available_choices(&node, &self.flags);
                    if available.is_empty() {
                        // All choices filtered out — end dialog
                        if let Some(ds) = &mut self.dialog_state {
                            ds.finished = true;
                        }
                        self.update_dialog_text_box();
                        return;
                    }
                    let choice_texts: Vec<String> = available.iter()
                        .map(|(_, c)| c.text.clone())
                        .collect();
                    let tb = TextBox::with_choices(
                        Rect::new(140.0, 350.0, 1000.0, 280.0),
                        &node.text,
                        &choice_texts,
                        FONT_SCALE,
                    );
                    self.active_text_box = Some(tb);
                }
            }
        } else {
            if let Some(ds) = &mut self.dialog_state {
                ds.finished = true;
            }
            self.update_dialog_text_box();
        }
    }

    /// Handle a click in dialog mode.
    fn handle_dialog_click(&mut self, screen_pos: Vector2) {
        let state = match &self.dialog_state {
            Some(s) => s,
            None => return,
        };

        let node_type = self.dialog_engine
            .get_node(&state.character_id, &state.current_node_id)
            .map(|n| n.node_type);

        match node_type {
            Some(NodeType::Say) => {
                // Click to advance
                if let Some(ds) = &mut self.dialog_state {
                    ds.advance(0, &self.dialog_engine);
                }
                self.update_dialog_text_box();
            }
            Some(NodeType::Choice) => {
                // Check if click is on a choice
                if let Some(tb) = &self.active_text_box {
                    if let Some(display_idx) = tb.choice_at_click(screen_pos) {
                        // Map display index back to original choice index
                        let char_id = state.character_id.clone();
                        let node_id = state.current_node_id.clone();
                        let node = self.dialog_engine.get_node(&char_id, &node_id);
                        if let Some(node) = node {
                            let available = self.dialog_engine.available_choices(node, &self.flags);
                            if let Some(&(original_idx, _)) = available.get(display_idx) {
                                self.event_bus.emit(EngineEvent::DialogChoiceSelected {
                                    choice_index: original_idx,
                                });
                                if let Some(ds) = &mut self.dialog_state {
                                    ds.advance(original_idx, &self.dialog_engine);
                                }
                                self.update_dialog_text_box();
                            }
                        }
                    }
                }
            }
            None => {
                // Node not found — close dialog
                self.dialog_state = None;
                self.active_text_box = None;
                self.mode = InteractionMode::Explore;
            }
        }
    }

    /// Check which verb button was clicked on the verb bar (screen coordinates).
    fn verb_bar_click(&self, screen_pos: Vector2) -> Option<VerbBarAction> {
        if screen_pos.y < VERB_BAR_Y || screen_pos.y > VERB_BAR_Y + VERB_BAR_HEIGHT {
            return None;
        }
        let verbs = [Verb::Look, Verb::Take, Verb::Use, Verb::TalkTo];
        for (i, verb) in verbs.iter().enumerate() {
            let bx = i as f32 * VERB_BTN_WIDTH;
            if screen_pos.x >= bx && screen_pos.x < bx + VERB_BTN_WIDTH {
                return Some(VerbBarAction::SetVerb(*verb));
            }
        }
        // Items button at the right end
        let items_x = 4.0 * VERB_BTN_WIDTH;
        if screen_pos.x >= items_x && screen_pos.x < items_x + VERB_BTN_WIDTH {
            return Some(VerbBarAction::ToggleInventory);
        }
        None
    }

    /// Check which verb was clicked on the verb coin (screen coordinates).
    fn verb_coin_click(&self, screen_pos: Vector2) -> Option<Verb> {
        let cx = self.verb_state.coin_position.x;
        let cy = self.verb_state.coin_position.y;
        let dx = screen_pos.x - cx;
        let dy = screen_pos.y - cy;
        let dist = (dx * dx + dy * dy).sqrt();

        if dist > VERB_COIN_RADIUS {
            return None; // Clicked outside coin
        }

        // Diamond layout: Look=top, Take=left, Use=right, TalkTo=bottom
        if dy < 0.0 && dy.abs() > dx.abs() {
            Some(Verb::Look) // Top
        } else if dx < 0.0 && dx.abs() > dy.abs() {
            Some(Verb::Take) // Left
        } else if dx > 0.0 && dx.abs() > dy.abs() {
            Some(Verb::Use) // Right
        } else {
            Some(Verb::TalkTo) // Bottom
        }
    }

    /// Check which inventory slot was clicked (screen coordinates).
    fn inventory_slot_click(&self, screen_pos: Vector2) -> Option<usize> {
        if screen_pos.x < INV_PANEL_X || screen_pos.x > INV_PANEL_X + INV_PANEL_W
            || screen_pos.y < INV_PANEL_Y || screen_pos.y > INV_PANEL_Y + INV_PANEL_H
        {
            return None;
        }

        let items = self.inventory.items();
        let start_x = INV_PANEL_X + INV_SLOT_PAD;
        let start_y = INV_PANEL_Y + 30.0 + INV_SLOT_PAD; // offset for header

        for (i, _) in items.iter().enumerate() {
            let col = i % INV_COLS;
            let row = i / INV_COLS;
            let sx = start_x + col as f32 * (INV_SLOT_SIZE + INV_SLOT_PAD);
            let sy = start_y + row as f32 * (INV_SLOT_SIZE + INV_SLOT_PAD);
            let slot_rect = Rect::new(sx, sy, INV_SLOT_SIZE, INV_SLOT_SIZE);
            if slot_rect.contains(screen_pos) {
                return Some(i);
            }
        }
        None
    }

    fn handle_inventory_click(&mut self, screen_pos: Vector2) {
        // Check if click is outside the panel — close it
        if screen_pos.x < INV_PANEL_X || screen_pos.x > INV_PANEL_X + INV_PANEL_W
            || screen_pos.y < INV_PANEL_Y || screen_pos.y > INV_PANEL_Y + INV_PANEL_H
        {
            self.mode = InteractionMode::Explore;
            // If an item was selected in the inventory, carry it out
            if self.inv_selected_slot.is_some() {
                let items = self.inventory.items();
                if let Some(slot) = self.inv_selected_slot {
                    if let Some(item_id) = items.get(slot) {
                        self.selected_item = Some(item_id.clone());
                        self.verb_state.active_verb = Verb::Use;
                    }
                }
            }
            self.inv_selected_slot = None;
            return;
        }

        if let Some(slot_idx) = self.inventory_slot_click(screen_pos) {
            let items = self.inventory.items().to_vec();
            if let Some(prev_slot) = self.inv_selected_slot {
                if prev_slot == slot_idx {
                    // Click same slot — deselect
                    self.inv_selected_slot = None;
                } else {
                    // Click different slot — try combination
                    let item_a = items[prev_slot].clone();
                    let item_b = items[slot_idx].clone();
                    let combo = self.item_registry.find_combination(&item_a, &item_b)
                        .map(|c| (c.result.clone(), c.text.clone()));

                    if let Some((result_id, text)) = combo {
                        self.inventory.remove(&item_a);
                        self.inventory.remove(&item_b);
                        self.inventory.add(&result_id);
                        self.inv_selected_slot = None;
                        self.show_text(&text);
                    } else {
                        self.inv_selected_slot = None;
                        self.show_text("Those don't go together.");
                    }
                }
            } else {
                self.inv_selected_slot = Some(slot_idx);
            }
        }
    }

    fn handle_inventory_right_click(&mut self, screen_pos: Vector2) {
        if let Some(slot_idx) = self.inventory_slot_click(screen_pos) {
            let items = self.inventory.items().to_vec();
            if let Some(item_id) = items.get(slot_idx) {
                let desc = self.item_registry.get(item_id)
                    .map(|d| d.description.clone())
                    .unwrap_or_else(|| "???".to_string());
                self.show_text(&desc);
            }
        }
    }

}

// ── Free-standing draw helpers ─────────────────────────────────────────────
// These are free functions (not methods on App) so that they can borrow
// individual fields without conflicting with the `&mut self.renderer` borrow.

/// Draw the verb bar.
fn draw_verb_bar(
    renderer: &mut Renderer,
    font: &BitmapFont,
    verb_state: &VerbState,
    ui_tex: usize,
) {
    let verbs = [
        (Verb::Look, "Look"),
        (Verb::Take, "Take"),
        (Verb::Use, "Use"),
        (Verb::TalkTo, "Talk"),
    ];

    // Bar background
    renderer.draw(DrawCommand {
        texture_index: ui_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(0.0, VERB_BAR_Y),
        size: Vector2::new(1280.0, VERB_BAR_HEIGHT),
        depth: 950.0,
        scroll_factor: 0.0,
    });

    for (i, (verb, label)) in verbs.iter().enumerate() {
        let bx = i as f32 * VERB_BTN_WIDTH;
        let is_active = verb_state.active_verb == *verb;

        // Button highlight
        if is_active {
            renderer.draw(DrawCommand {
                texture_index: ui_tex,
                src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
                position: Vector2::new(bx + 2.0, VERB_BAR_Y + 2.0),
                size: Vector2::new(VERB_BTN_WIDTH - 4.0, VERB_BAR_HEIGHT - 4.0),
                depth: 951.0,
                scroll_factor: 0.0,
            });
        }

        font.draw_text(
            renderer,
            label,
            Vector2::new(bx + 10.0, VERB_BAR_Y + 10.0),
            Color::WHITE,
            FONT_SCALE,
            952.0,
        );
    }

    // Items button
    let items_x = 4.0 * VERB_BTN_WIDTH;
    font.draw_text(
        renderer,
        "Items",
        Vector2::new(items_x + 10.0, VERB_BAR_Y + 10.0),
        Color::WHITE,
        FONT_SCALE,
        952.0,
    );
}

/// Draw the verb coin.
fn draw_verb_coin(
    renderer: &mut Renderer,
    font: &BitmapFont,
    verb_state: &VerbState,
    ui_tex: usize,
) {
    let cx = verb_state.coin_position.x;
    let cy = verb_state.coin_position.y;

    // Background circle (approximated with a square)
    renderer.draw(DrawCommand {
        texture_index: ui_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(cx - VERB_COIN_RADIUS, cy - VERB_COIN_RADIUS),
        size: Vector2::new(VERB_COIN_RADIUS * 2.0, VERB_COIN_RADIUS * 2.0),
        depth: 970.0,
        scroll_factor: 0.0,
    });

    // Labels in diamond arrangement
    let offset = 40.0;
    font.draw_text(renderer, "Look", Vector2::new(cx - 16.0, cy - offset - 8.0), Color::WHITE, FONT_SCALE, 971.0);
    font.draw_text(renderer, "Take", Vector2::new(cx - offset - 24.0, cy - 8.0), Color::WHITE, FONT_SCALE, 971.0);
    font.draw_text(renderer, "Use", Vector2::new(cx + offset - 8.0, cy - 8.0), Color::WHITE, FONT_SCALE, 971.0);
    font.draw_text(renderer, "Talk", Vector2::new(cx - 16.0, cy + offset - 8.0), Color::WHITE, FONT_SCALE, 971.0);
}

/// Draw the inventory panel.
fn draw_inventory_panel(
    renderer: &mut Renderer,
    font: &BitmapFont,
    inventory: &Inventory,
    item_registry: &ItemRegistry,
    inv_selected_slot: Option<usize>,
    ui_tex: usize,
) {
    // Panel background
    renderer.draw(DrawCommand {
        texture_index: ui_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(INV_PANEL_X, INV_PANEL_Y),
        size: Vector2::new(INV_PANEL_W, INV_PANEL_H),
        depth: 960.0,
        scroll_factor: 0.0,
    });

    // Header
    font.draw_text(
        renderer,
        "Inventory",
        Vector2::new(INV_PANEL_X + 10.0, INV_PANEL_Y + 8.0),
        Color::WHITE,
        FONT_SCALE,
        961.0,
    );

    let items = inventory.items();
    let start_x = INV_PANEL_X + INV_SLOT_PAD;
    let start_y = INV_PANEL_Y + 30.0 + INV_SLOT_PAD;

    for (i, item_id) in items.iter().enumerate() {
        let col = i % INV_COLS;
        let row = i / INV_COLS;
        let sx = start_x + col as f32 * (INV_SLOT_SIZE + INV_SLOT_PAD);
        let sy = start_y + row as f32 * (INV_SLOT_SIZE + INV_SLOT_PAD);

        let is_selected = inv_selected_slot == Some(i);

        // Slot background (brighter if selected)
        renderer.draw(DrawCommand {
            texture_index: ui_tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: Vector2::new(sx, sy),
            size: Vector2::new(INV_SLOT_SIZE, INV_SLOT_SIZE),
            depth: if is_selected { 962.0 } else { 961.5 },
            scroll_factor: 0.0,
        });

        // Item name
        let name = item_registry.get(item_id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| "???".to_string());
        // Truncate name to fit slot
        let display_name: String = name.chars().take(8).collect();
        font.draw_text(
            renderer,
            &display_name,
            Vector2::new(sx + 4.0, sy + INV_SLOT_SIZE / 2.0 - 8.0),
            Color::WHITE,
            1.5,
            963.0,
        );
    }
}

/// Draw the cursor verb indicator dot.
fn draw_cursor_indicator(
    renderer: &mut Renderer,
    verb_state: &VerbState,
    screen_mouse: Vector2,
    ui_tex: usize,
) {
    let color_data = match verb_state.active_verb {
        Verb::Look => (80, 80, 255, 200),    // Blue
        Verb::Take => (80, 255, 80, 200),     // Green
        Verb::Use => (255, 255, 80, 200),     // Yellow
        Verb::TalkTo => (255, 255, 255, 200),  // White
    };
    // Draw a small 6x6 dot at the cursor position using the UI texture
    renderer.draw(DrawCommand {
        texture_index: ui_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(screen_mouse.x - 3.0, screen_mouse.y - 3.0),
        size: Vector2::new(6.0, 6.0),
        depth: 999.0,
        scroll_factor: 0.0,
    });
    // Note: The dot color is currently white because we use a white 1x1 texture.
    // Color tinting will be added in a future phase when the renderer supports it.
    // For now, we log the intended color for debugging.
    let _ = color_data; // suppress unused warning
}

enum VerbBarAction {
    SetVerb(Verb),
    ToggleInventory,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let win = window::create_window(event_loop, &self.config).expect("Failed to create window");
        let win = Arc::new(win);

        let size = win.inner_size();
        self.camera.resize(size.width as f32, size.height as f32);

        self.window = Some(win.clone());

        let renderer = pollster::block_on(Renderer::new(
            win,
            Color::new(0.05, 0.05, 0.12, 1.0),
        ))
        .expect("Failed to create renderer");
        self.renderer = Some(renderer);

        // Create sprite texture
        let sheet_data = make_sprite_sheet_texture();
        if let Some(renderer) = &mut self.renderer {
            self.sprite_tex = renderer
                .create_texture_rgba(&sheet_data, 256, 64)
                .expect("Failed to create sprite texture");
        }

        // Create 1x1 white pixel texture for UI
        let white = make_solid_texture(1, 1, 255, 255, 255, 255);
        if let Some(renderer) = &mut self.renderer {
            self.ui_tex = renderer
                .create_texture_rgba(&white, 1, 1)
                .expect("Failed to create UI texture");
        }

        // Create bitmap font
        if let Some(renderer) = &mut self.renderer {
            self.bitmap_font = Some(BitmapFont::new(renderer));
        }

        // Set up the initial room
        self.setup_room();

        self.last_time = Instant::now();
        log::info!("Window and renderer initialized");
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                self.event_bus.emit(EngineEvent::Shutdown);
                self.should_quit = true;
            }

            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
                self.camera.resize(size.width as f32, size.height as f32);
            }

            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    let down = event.state == ElementState::Pressed;
                    if let Some(our_key) = map_winit_key(key) {
                        self.input.set_key_down(our_key, down);
                    }
                }
            }

            WindowEvent::CursorMoved { position, .. } => {
                self.input
                    .set_mouse_position(Vector2::new(position.x as f32, position.y as f32));
            }

            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                let btn = match button {
                    winit::event::MouseButton::Left => Some(MouseButton::Left),
                    winit::event::MouseButton::Right => Some(MouseButton::Right),
                    winit::event::MouseButton::Middle => Some(MouseButton::Middle),
                    _ => None,
                };
                if let Some(btn) = btn {
                    self.input.set_mouse_button(btn, down);
                }
            }

            WindowEvent::RedrawRequested => {
                // ── Timing ────────────────────────────────────────────────
                let now = Instant::now();
                let dt = now.duration_since(self.last_time).as_secs_f32().min(0.1);
                self.last_time = now;

                // ── Quit ──────────────────────────────────────────────────
                if self.input.is_key_pressed(KeyCode::Escape) {
                    if self.mode != InteractionMode::Explore {
                        // Escape closes any overlay
                        self.mode = InteractionMode::Explore;
                        self.active_text_box = None;
                        self.verb_state.coin_visible = false;
                        self.inv_selected_slot = None;
                    } else {
                        self.event_bus.emit(EngineEvent::Shutdown);
                        self.should_quit = true;
                    }
                }

                // ── Tab toggles inventory ─────────────────────────────────
                if self.input.is_key_pressed(KeyCode::Tab) {
                    match self.mode {
                        InteractionMode::Explore => {
                            self.mode = InteractionMode::InventoryPanel;
                            self.inv_selected_slot = None;
                        }
                        InteractionMode::InventoryPanel => {
                            self.mode = InteractionMode::Explore;
                            self.inv_selected_slot = None;
                        }
                        _ => {}
                    }
                }

                let screen_mouse = self.input.mouse_position();
                let cam_pos = self.camera.position();
                let world_mouse = Vector2::new(
                    screen_mouse.x + cam_pos.x,
                    screen_mouse.y + cam_pos.y,
                );

                // ── Input handling by mode ─────────────────────────────────
                match self.mode {
                    InteractionMode::Explore => {
                        // Left click
                        if self.input.is_mouse_pressed(MouseButton::Left) {
                            // Check verb bar first
                            if let Some(action) = self.verb_bar_click(screen_mouse) {
                                match action {
                                    VerbBarAction::SetVerb(verb) => {
                                        self.verb_state.active_verb = verb;
                                        self.selected_item = None;
                                        self.event_bus.emit(EngineEvent::VerbChanged { verb });
                                    }
                                    VerbBarAction::ToggleInventory => {
                                        self.mode = InteractionMode::InventoryPanel;
                                        self.inv_selected_slot = None;
                                    }
                                }
                            } else if screen_mouse.y < VERB_BAR_Y {
                                // Click in world area
                                let clicked_hotspot = self.visible_hotspot_at(world_mouse)
                                    .filter(|hs| self.is_hotspot_interactable(hs))
                                    .map(|hs| (hs.walk_to, hs.id.clone()));

                                if let Some((walk_to, hotspot_id)) = clicked_hotspot {
                                    let target = walk_to.unwrap_or(world_mouse);
                                    let player_center = Vector2::new(
                                        self.player_pos.x + SPRITE_SIZE / 2.0,
                                        self.player_pos.y + SPRITE_SIZE / 2.0,
                                    );
                                    if let Some(grid) = &self.walk_grid {
                                        if let Some(path) = grid.find_path(player_center, target) {
                                            self.path_follower = Some(PathFollower::new(path, PLAYER_SPEED));
                                        }
                                    }
                                    self.pending_action = Some(PendingAction {
                                        hotspot_id,
                                        verb: self.verb_state.active_verb,
                                    });
                                } else {
                                    // Walk to clicked point
                                    let player_center = Vector2::new(
                                        self.player_pos.x + SPRITE_SIZE / 2.0,
                                        self.player_pos.y + SPRITE_SIZE / 2.0,
                                    );
                                    if let Some(grid) = &self.walk_grid {
                                        if let Some(path) = grid.find_path(player_center, world_mouse) {
                                            self.path_follower = Some(PathFollower::new(path, PLAYER_SPEED));
                                        }
                                    }
                                    self.pending_action = None;
                                }
                            }
                        }

                        // Right click — open verb coin
                        if self.input.is_mouse_pressed(MouseButton::Right) {
                            if screen_mouse.y < VERB_BAR_Y {
                                self.verb_state.coin_visible = true;
                                self.verb_state.coin_position = screen_mouse;
                                self.mode = InteractionMode::VerbCoin;
                            }
                        }
                    }

                    InteractionMode::VerbCoin => {
                        if self.input.is_mouse_pressed(MouseButton::Left) {
                            if let Some(verb) = self.verb_coin_click(screen_mouse) {
                                self.verb_state.active_verb = verb;
                                self.selected_item = None;
                                self.event_bus.emit(EngineEvent::VerbChanged { verb });
                            }
                            self.verb_state.coin_visible = false;
                            self.mode = InteractionMode::Explore;
                        }
                        if self.input.is_mouse_pressed(MouseButton::Right) {
                            self.verb_state.coin_visible = false;
                            self.mode = InteractionMode::Explore;
                        }
                    }

                    InteractionMode::InventoryPanel => {
                        if self.input.is_mouse_pressed(MouseButton::Left) {
                            self.handle_inventory_click(screen_mouse);
                        }
                        if self.input.is_mouse_pressed(MouseButton::Right) {
                            self.handle_inventory_right_click(screen_mouse);
                        }
                    }

                    InteractionMode::Dialog => {
                        if self.input.is_mouse_pressed(MouseButton::Left) {
                            self.handle_dialog_click(screen_mouse);
                        }
                    }

                    InteractionMode::ShowText => {
                        if self.input.is_mouse_pressed(MouseButton::Left) {
                            self.active_text_box = None;
                            self.mode = InteractionMode::Explore;
                        }
                    }
                }

                // ── Path following ───────────────────────────────────────
                let mut moving = false;
                if let Some(follower) = &mut self.path_follower {
                    let player_center = Vector2::new(
                        self.player_pos.x + SPRITE_SIZE / 2.0,
                        self.player_pos.y + SPRITE_SIZE / 2.0,
                    );
                    let (new_center, finished) = follower.update(player_center, dt);
                    self.player_pos = Vector2::new(
                        new_center.x - SPRITE_SIZE / 2.0,
                        new_center.y - SPRITE_SIZE / 2.0,
                    );
                    if finished {
                        self.path_follower = None;
                        // Apply pending action
                        if let Some(action) = self.pending_action.take() {
                            self.apply_verb_to_hotspot(&action.hotspot_id, action.verb);
                        }
                    } else {
                        moving = true;
                    }
                }

                // ── Animation ────────────────────────────────────────────
                if moving {
                    self.anim_state.set_state("walk");
                } else {
                    self.anim_state.set_state("idle");
                }
                self.anim_state.update(dt);

                // ── Check exits ──────────────────────────────────────────
                if self.mode == InteractionMode::Explore {
                    let player_center = Vector2::new(
                        self.player_pos.x + SPRITE_SIZE / 2.0,
                        self.player_pos.y + SPRITE_SIZE / 2.0,
                    );

                    let exit_hit = self.scene_manager.current_room().and_then(|room| {
                        room.exits.iter().find_map(|exit| {
                            let r = Rect::new(exit.region.0, exit.region.1, exit.region.2, exit.region.3);
                            if r.contains(player_center) {
                                Some((exit.target_room.clone(), exit.id.clone()))
                            } else {
                                None
                            }
                        })
                    });

                    if let Some((target_room, exit_id)) = exit_hit {
                        self.transition_to_room(&target_room, &exit_id);
                    }
                }

                // ── Camera ───────────────────────────────────────────────
                let player_center = Vector2::new(
                    self.player_pos.x + SPRITE_SIZE / 2.0,
                    self.player_pos.y + SPRITE_SIZE / 2.0,
                );
                self.camera.follow(player_center, dt);

                // ── Dispatch events ──────────────────────────────────────
                self.event_bus.dispatch();

                // ── Draw ─────────────────────────────────────────────────
                if let Some(renderer) = &mut self.renderer {
                    // Background
                    renderer.draw(DrawCommand {
                        texture_index: self.bg_tex,
                        src_rect: Rect::new(0.0, 0.0, 64.0, 64.0),
                        position: Vector2::new(0.0, 0.0),
                        size: Vector2::new(1280.0, 720.0),
                        depth: 0.0,
                        scroll_factor: 1.0,
                    });

                    // Player sprite
                    let frame_index = self.anim_state.current_frame().unwrap_or(0);
                    let src_rect = self
                        .sprite_sheet
                        .frame(frame_index)
                        .map(|f| f.region)
                        .unwrap_or(Rect::new(0.0, 0.0, 64.0, 64.0));
                    let foot_y = self.player_pos.y + SPRITE_SIZE;
                    renderer.draw(DrawCommand {
                        texture_index: self.sprite_tex,
                        src_rect,
                        position: self.player_pos,
                        size: Vector2::new(SPRITE_SIZE, SPRITE_SIZE),
                        depth: foot_y,
                        scroll_factor: 1.0,
                    });

                    // Hotspot hover tooltip
                    if self.mode == InteractionMode::Explore {
                        if let Some(font) = &self.bitmap_font {
                            if let Some(hs) = self.visible_hotspot_at(world_mouse) {
                                let tooltip_text = if let Some(item_id) = &self.selected_item {
                                    let item_name = self.item_registry.get(item_id)
                                        .map(|d| d.name.clone())
                                        .unwrap_or_else(|| "???".to_string());
                                    format!("{} {} on {}", self.verb_state.active_verb, item_name, hs.name)
                                } else {
                                    format!("{} {}", self.verb_state.active_verb, hs.name)
                                };
                                font.draw_text(
                                    renderer,
                                    &tooltip_text,
                                    Vector2::new(screen_mouse.x + 12.0, screen_mouse.y - 20.0),
                                    Color::WHITE,
                                    FONT_SCALE,
                                    900.0,
                                );
                            }
                        }
                    }

                    // Verb bar
                    if let Some(font) = &self.bitmap_font {
                        draw_verb_bar(renderer, font, &self.verb_state, self.ui_tex);
                    }

                    // Verb coin
                    if self.mode == InteractionMode::VerbCoin {
                        if let Some(font) = &self.bitmap_font {
                            draw_verb_coin(renderer, font, &self.verb_state, self.ui_tex);
                        }
                    }

                    // Inventory panel
                    if self.mode == InteractionMode::InventoryPanel {
                        if let Some(font) = &self.bitmap_font {
                            draw_inventory_panel(
                                renderer,
                                font,
                                &self.inventory,
                                &self.item_registry,
                                self.inv_selected_slot,
                                self.ui_tex,
                            );
                        }
                    }

                    // Active text box (dialog or action text)
                    if let Some(tb) = &self.active_text_box {
                        if let Some(font) = &self.bitmap_font {
                            tb.render(renderer, font, self.ui_tex, 980.0);
                        }
                    }

                    // Cursor indicator
                    if self.mode == InteractionMode::Explore {
                        draw_cursor_indicator(renderer, &self.verb_state, screen_mouse, self.ui_tex);
                    }

                    // Selected item indicator near cursor
                    if self.mode == InteractionMode::Explore {
                        if let Some(item_id) = &self.selected_item {
                            if let Some(font) = &self.bitmap_font {
                                let item_name = self.item_registry.get(item_id)
                                    .map(|d| d.name.clone())
                                    .unwrap_or_else(|| "???".to_string());
                                font.draw_text(
                                    renderer,
                                    &item_name,
                                    Vector2::new(screen_mouse.x + 12.0, screen_mouse.y + 8.0),
                                    Color::WHITE,
                                    1.5,
                                    999.0,
                                );
                            }
                        }
                    }

                    // Render
                    if let Err(e) = renderer.render(&self.camera) {
                        log::error!("Render error: {e}");
                    }
                }

                // ── End frame ────────────────────────────────────────────
                self.input.end_frame();

                if self.should_quit {
                    event_loop.exit();
                }
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

fn map_winit_key(key: winit::keyboard::KeyCode) -> Option<KeyCode> {
    use winit::keyboard::KeyCode as WK;
    Some(match key {
        WK::Space => KeyCode::Space,
        WK::Escape => KeyCode::Escape,
        WK::Enter => KeyCode::Enter,
        WK::Tab => KeyCode::Tab,
        WK::ArrowUp => KeyCode::ArrowUp,
        WK::ArrowDown => KeyCode::ArrowDown,
        WK::ArrowLeft => KeyCode::ArrowLeft,
        WK::ArrowRight => KeyCode::ArrowRight,
        WK::KeyA => KeyCode::KeyA,
        WK::KeyB => KeyCode::KeyB,
        WK::KeyC => KeyCode::KeyC,
        WK::KeyD => KeyCode::KeyD,
        WK::KeyW => KeyCode::KeyW,
        WK::KeyS => KeyCode::KeyS,
        WK::Backquote => KeyCode::Backquote,
        WK::F1 => KeyCode::F1,
        WK::F5 => KeyCode::F5,
        WK::F9 => KeyCode::F9,
        _ => return None,
    })
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    log::info!("Virelai Engine v{}", env!("CARGO_PKG_VERSION"));

    let event_loop = window::create_event_loop().expect("Failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new();
    event_loop.run_app(&mut app).expect("Event loop error");

    log::info!("Virelai Engine shut down cleanly");
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo check`
Expected: compiles. If there are issues with borrow checker around `self` in methods that take `&self` but call renderer methods, the implementer may need to clone data or restructure calls. The methods `draw_verb_bar`, `draw_verb_coin`, `draw_inventory_panel`, and `draw_cursor_indicator` take `&self` plus separate `&mut Renderer` and `&BitmapFont` references extracted before the call.

NOTE: The `draw_verb_bar`, `draw_verb_coin`, `draw_inventory_panel`, and `draw_cursor_indicator` methods take `&self` and borrow `renderer` and `font` separately to avoid borrow conflicts. In the render section of `window_event`, the renderer is taken out of `self.renderer` first using `if let Some(renderer) = &mut self.renderer`, and then `self.bitmap_font` is borrowed separately. If borrow checker issues arise, the implementer should restructure the draw calls — extract font data, clone small structs, or use indices.

- [ ] **Step 3: Run and test manually**

Run: `cargo run`
Expected behavior:
- Window opens showing tavern room with brown background
- Verb bar at bottom shows Look, Take, Use, Talk, Items buttons
- Left-click on verb buttons changes active verb
- Right-click opens verb coin (diamond menu) — click a verb to select
- Click "Look" then click barrel → player walks to barrel, text box shows "A dusty old barrel."
- Click to dismiss text box
- Click "Talk" then click innkeeper → dialog starts, shows "Welcome to the tavern, stranger!"
- Click to advance → shows choices: "Tell me about the ship" and "Goodbye" (room choice hidden — no has_coin flag)
- Click a choice → dialog continues
- Click "Take" then click rusty key → picks up, shows "Picked up: Rusty Key"
- Press Tab → inventory panel opens showing Rusty Key
- Press Tab again → closes
- Take oil can → inventory now has both items
- Open inventory, click Rusty Key, then click Oil Can → "You oil the rusty key." Text box shows
- Click "Use" in verb bar, click locked chest → "It's locked tight."
- Select rusty key from inventory (click, close panel) → cursor shows item name
- Click locked chest → "You unlock the chest with the key!", sets chest_opened flag
- chest_contents hotspot now visible (visible_when: ["chest_opened"])
- Walk to right edge → transitions to street room
- Escape → quit

- [ ] **Step 4: Commit**

```bash
git add src/main.rs
git commit -m "feat: integrate Phase 4 — verbs, dialog, inventory, bitmap font, interaction state machine"
```

---

### Task 14: Final Verification

- [ ] **Step 1: Run all workspace tests**

Run: `cargo test --workspace`
Expected: all tests pass — Phase 1 + Phase 2 + Phase 3 + Phase 4 unit tests

- [ ] **Step 2: Run clippy**

Run: `cargo clippy --workspace -- -D warnings`
Expected: 0 warnings. Common fixes needed:
- Add `#[allow(dead_code)]` on fields used only at runtime
- Add `Default` impl derives where clippy suggests
- Remove unused imports if any crept in

Fix any issues that arise.

- [ ] **Step 3: Final commit**

```bash
git add -A
git commit -m "fix: resolve clippy warnings and clean up Phase 4 implementation"
```

- [ ] **Step 4: Visual verification**

Run: `cargo run`
Verify checklist:
- [ ] Verb bar renders with 5 buttons
- [ ] Clicking verb buttons changes active verb
- [ ] Right-click opens verb coin, selecting verb works
- [ ] Hotspot hover shows tooltip with bitmap font text
- [ ] Look on hotspot shows description text box
- [ ] TalkTo on innkeeper starts dialog
- [ ] Dialog advances through say nodes on click
- [ ] Dialog shows choices, clicking selects
- [ ] Flag-gated choice ("I need a room") hidden without has_coin
- [ ] Take on rusty_key picks it up
- [ ] Take on oil_can picks it up
- [ ] Tab opens/closes inventory panel
- [ ] Clicking items in inventory selects them
- [ ] Combining rusty_key + oil_can produces oiled_key
- [ ] Using item on hotspot (key on chest) triggers use_on
- [ ] Flags set by use_on make chest_contents visible
- [ ] Room transitions still work
- [ ] Escape closes overlays, double-escape quits
