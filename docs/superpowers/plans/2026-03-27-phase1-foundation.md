# Phase 1: Foundation & Window — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Set up the Cargo workspace, core types, event bus, basic wgpu rendering, and input handling — the foundation everything else builds on.

**Architecture:** Cargo workspace with three crates (`virelai_core`, `virelai_render`, `virelai_input`) plus a `virelai` root binary that ties them together in a game loop. The event bus in `virelai_core` is the communication backbone. `virelai_render` creates a wgpu-powered window and clears it. `virelai_input` captures keyboard/mouse via winit and emits events.

**Tech Stack:** Rust 2021 edition, wgpu 23.x, winit 30.x, egui (not yet), gilrs (not yet). Dev dependencies: `pretty_assertions`, `env_logger`, `log`.

---

## File Structure

```
virelai/
  Cargo.toml                          # Workspace root
  .gitignore
  crates/
    virelai_core/
      Cargo.toml
      src/
        lib.rs                         # Re-exports
        types.rs                       # Vector2, Color, Rect, EntityId
        events.rs                      # Event enum, EventBus, handler registration
        error.rs                       # VirelaiError, Result alias
    virelai_render/
      Cargo.toml
      src/
        lib.rs                         # Re-exports
        renderer.rs                    # Renderer struct, init, begin_frame, end_frame
        window.rs                      # Window creation, resize handling
    virelai_input/
      Cargo.toml
      src/
        lib.rs                         # Re-exports
        input_state.rs                 # InputState — tracks key/mouse state per frame
        action_map.rs                  # ActionMap — named actions bound to keys
  src/
    main.rs                            # Game loop, wires everything together
```

---

### Task 1: Workspace & Project Scaffolding

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `.gitignore`
- Create: `crates/virelai_core/Cargo.toml`
- Create: `crates/virelai_core/src/lib.rs`
- Create: `crates/virelai_render/Cargo.toml`
- Create: `crates/virelai_render/src/lib.rs`
- Create: `crates/virelai_input/Cargo.toml`
- Create: `crates/virelai_input/src/lib.rs`
- Create: `src/main.rs`

- [ ] **Step 1: Create workspace Cargo.toml**

```toml
# Cargo.toml (workspace root)
[workspace]
resolver = "2"
members = [
    "crates/virelai_core",
    "crates/virelai_render",
    "crates/virelai_input",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT"
repository = "https://github.com/YOUR_USERNAME/virelai"

[workspace.dependencies]
virelai_core = { path = "crates/virelai_core" }
virelai_render = { path = "crates/virelai_render" }
virelai_input = { path = "crates/virelai_input" }
log = "0.4"
env_logger = "0.11"
pollster = "0.4"
pretty_assertions = "1"

[package]
name = "virelai"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core = { workspace = true }
virelai_render = { workspace = true }
virelai_input = { workspace = true }
winit = "30"
pollster.workspace = true
log.workspace = true
env_logger.workspace = true
```

- [ ] **Step 2: Create .gitignore**

```gitignore
/target
.superpowers/
*.swp
*.swo
.DS_Store
Thumbs.db
```

- [ ] **Step 3: Create virelai_core crate**

```toml
# crates/virelai_core/Cargo.toml
[package]
name = "virelai_core"
version.workspace = true
edition.workspace = true

[dependencies]
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_core/src/lib.rs
pub mod types;
pub mod events;
pub mod error;

pub use types::*;
pub use events::*;
pub use error::*;
```

- [ ] **Step 4: Create virelai_render crate**

```toml
# crates/virelai_render/Cargo.toml
[package]
name = "virelai_render"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
wgpu = "23"
winit = "30"
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_render/src/lib.rs
pub mod renderer;
pub mod window;
```

- [ ] **Step 5: Create virelai_input crate**

```toml
# crates/virelai_input/Cargo.toml
[package]
name = "virelai_input"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
winit = "30"
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_input/src/lib.rs
pub mod input_state;
pub mod action_map;
```

- [ ] **Step 6: Create minimal main.rs**

```rust
// src/main.rs
fn main() {
    env_logger::init();
    log::info!("Virelai Engine v{}", env!("CARGO_PKG_VERSION"));
    println!("Virelai Engine starting...");
}
```

- [ ] **Step 7: Verify workspace compiles**

Run: `cargo build`
Expected: Compiles successfully with no errors.

- [ ] **Step 8: Commit**

```bash
git add -A
git commit -m "feat: scaffold Cargo workspace with core, render, and input crates"
```

---

### Task 2: Core Types (virelai_core::types)

**Files:**
- Create: `crates/virelai_core/src/types.rs`
- Test: `crates/virelai_core/tests/types_test.rs`

- [ ] **Step 1: Write failing tests for core types**

```rust
// crates/virelai_core/tests/types_test.rs
use pretty_assertions::assert_eq;
use virelai_core::types::*;

#[test]
fn vector2_addition() {
    let a = Vector2::new(1.0, 2.0);
    let b = Vector2::new(3.0, 4.0);
    let result = a + b;
    assert_eq!(result, Vector2::new(4.0, 6.0));
}

#[test]
fn vector2_subtraction() {
    let a = Vector2::new(5.0, 7.0);
    let b = Vector2::new(2.0, 3.0);
    assert_eq!(a - b, Vector2::new(3.0, 4.0));
}

#[test]
fn vector2_scalar_multiply() {
    let v = Vector2::new(3.0, 4.0);
    assert_eq!(v * 2.0, Vector2::new(6.0, 8.0));
}

#[test]
fn vector2_length() {
    let v = Vector2::new(3.0, 4.0);
    assert!((v.length() - 5.0).abs() < f32::EPSILON);
}

#[test]
fn vector2_distance() {
    let a = Vector2::new(0.0, 0.0);
    let b = Vector2::new(3.0, 4.0);
    assert!((a.distance_to(b) - 5.0).abs() < f32::EPSILON);
}

#[test]
fn vector2_zero() {
    assert_eq!(Vector2::ZERO, Vector2::new(0.0, 0.0));
}

#[test]
fn color_from_rgba() {
    let c = Color::rgba(255, 128, 0, 255);
    assert_eq!(c.r, 1.0);
    assert!((c.g - 0.502).abs() < 0.01);
    assert_eq!(c.b, 0.0);
    assert_eq!(c.a, 1.0);
}

#[test]
fn color_to_array() {
    let c = Color::new(0.5, 0.6, 0.7, 1.0);
    assert_eq!(c.to_array(), [0.5, 0.6, 0.7, 1.0]);
}

#[test]
fn color_presets() {
    assert_eq!(Color::WHITE, Color::new(1.0, 1.0, 1.0, 1.0));
    assert_eq!(Color::BLACK, Color::new(0.0, 0.0, 0.0, 1.0));
    assert_eq!(Color::TRANSPARENT, Color::new(0.0, 0.0, 0.0, 0.0));
}

#[test]
fn rect_contains_point() {
    let r = Rect::new(10.0, 20.0, 100.0, 50.0);
    assert!(r.contains(Vector2::new(50.0, 40.0)));
    assert!(!r.contains(Vector2::new(5.0, 40.0)));
    assert!(!r.contains(Vector2::new(50.0, 80.0)));
}

#[test]
fn rect_intersects() {
    let a = Rect::new(0.0, 0.0, 10.0, 10.0);
    let b = Rect::new(5.0, 5.0, 10.0, 10.0);
    let c = Rect::new(20.0, 20.0, 5.0, 5.0);
    assert!(a.intersects(&b));
    assert!(!a.intersects(&c));
}

#[test]
fn entity_id_uniqueness() {
    let a = EntityId::new();
    let b = EntityId::new();
    assert_ne!(a, b);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_core`
Expected: Compilation errors — types not defined yet.

- [ ] **Step 3: Implement core types**

```rust
// crates/virelai_core/src/types.rs
use std::ops::{Add, Sub, Mul};
use std::sync::atomic::{AtomicU64, Ordering};

/// 2D vector / point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn distance_to(self, other: Self) -> f32 {
        (self - other).length()
    }

    pub fn normalized(self) -> Self {
        let len = self.length();
        if len == 0.0 {
            Self::ZERO
        } else {
            Self::new(self.x / len, self.y / len)
        }
    }
}

impl Add for Vector2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vector2 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f32> for Vector2 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

/// RGBA color with f32 components (0.0–1.0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Self = Self { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
    pub const BLACK: Self = Self { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    pub const TRANSPARENT: Self = Self { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };

    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

/// Axis-aligned rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn contains(&self, point: Vector2) -> bool {
        point.x >= self.x
            && point.x <= self.x + self.width
            && point.y >= self.y
            && point.y <= self.y + self.height
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
}

/// Globally unique entity identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityId(u64);

static NEXT_ENTITY_ID: AtomicU64 = AtomicU64::new(1);

impl EntityId {
    pub fn new() -> Self {
        Self(NEXT_ENTITY_ID.fetch_add(1, Ordering::Relaxed))
    }

    pub fn raw(self) -> u64 {
        self.0
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_core`
Expected: All tests pass.

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_core/src/types.rs crates/virelai_core/tests/types_test.rs
git commit -m "feat(core): add Vector2, Color, Rect, and EntityId types"
```

---

### Task 3: Error Types (virelai_core::error)

**Files:**
- Create: `crates/virelai_core/src/error.rs`

- [ ] **Step 1: Write error types**

```rust
// crates/virelai_core/src/error.rs
use std::fmt;

/// All Virelai engine errors.
#[derive(Debug)]
pub enum VirelaiError {
    /// Rendering subsystem error.
    Render(String),
    /// Asset loading / pipeline error.
    Asset(String),
    /// Scene loading or validation error.
    Scene(String),
    /// Script execution error.
    Script(String),
    /// Audio subsystem error.
    Audio(String),
    /// IO error wrapper.
    Io(std::io::Error),
    /// Generic error with message.
    Other(String),
}

impl fmt::Display for VirelaiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Render(msg) => write!(f, "Render error: {msg}"),
            Self::Asset(msg) => write!(f, "Asset error: {msg}"),
            Self::Scene(msg) => write!(f, "Scene error: {msg}"),
            Self::Script(msg) => write!(f, "Script error: {msg}"),
            Self::Audio(msg) => write!(f, "Audio error: {msg}"),
            Self::Io(err) => write!(f, "IO error: {err}"),
            Self::Other(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for VirelaiError {}

impl From<std::io::Error> for VirelaiError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

/// Convenience Result alias.
pub type VirelaiResult<T> = Result<T, VirelaiError>;
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build -p virelai_core`
Expected: Compiles with no errors.

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_core/src/error.rs
git commit -m "feat(core): add VirelaiError type and Result alias"
```

---

### Task 4: Event Bus (virelai_core::events)

**Files:**
- Create: `crates/virelai_core/src/events.rs`
- Test: `crates/virelai_core/tests/events_test.rs`

- [ ] **Step 1: Write failing tests for event bus**

```rust
// crates/virelai_core/tests/events_test.rs
use std::cell::RefCell;
use std::rc::Rc;
use virelai_core::events::*;

#[test]
fn emit_and_handle_event() {
    let mut bus = EventBus::new();
    let received = Rc::new(RefCell::new(Vec::new()));
    let received_clone = received.clone();

    bus.subscribe(EventPriority::Script, move |event: &EngineEvent| {
        if let EngineEvent::FlagChanged { key, .. } = event {
            received_clone.borrow_mut().push(key.clone());
        }
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged {
        key: "test_flag".into(),
        value: true,
    });
    bus.dispatch();

    assert_eq!(*received.borrow(), vec!["test_flag".to_string()]);
}

#[test]
fn events_dispatched_in_priority_order() {
    let mut bus = EventBus::new();
    let order = Rc::new(RefCell::new(Vec::new()));

    let o1 = order.clone();
    bus.subscribe(EventPriority::Script, move |_: &EngineEvent| {
        o1.borrow_mut().push("script");
        EventResult::Continue
    });

    let o2 = order.clone();
    bus.subscribe(EventPriority::System, move |_: &EngineEvent| {
        o2.borrow_mut().push("system");
        EventResult::Continue
    });

    let o3 = order.clone();
    bus.subscribe(EventPriority::Plugin, move |_: &EngineEvent| {
        o3.borrow_mut().push("plugin");
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged {
        key: "x".into(),
        value: true,
    });
    bus.dispatch();

    assert_eq!(*order.borrow(), vec!["system", "plugin", "script"]);
}

#[test]
fn consumed_event_stops_propagation() {
    let mut bus = EventBus::new();
    let reached_script = Rc::new(RefCell::new(false));

    bus.subscribe(EventPriority::System, |_: &EngineEvent| {
        EventResult::Consumed
    });

    let flag = reached_script.clone();
    bus.subscribe(EventPriority::Script, move |_: &EngineEvent| {
        *flag.borrow_mut() = true;
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged {
        key: "x".into(),
        value: true,
    });
    bus.dispatch();

    assert!(!*reached_script.borrow());
}

#[test]
fn multiple_events_dispatch_in_order() {
    let mut bus = EventBus::new();
    let keys = Rc::new(RefCell::new(Vec::new()));
    let keys_clone = keys.clone();

    bus.subscribe(EventPriority::System, move |event: &EngineEvent| {
        if let EngineEvent::FlagChanged { key, .. } = event {
            keys_clone.borrow_mut().push(key.clone());
        }
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged { key: "a".into(), value: true });
    bus.emit(EngineEvent::FlagChanged { key: "b".into(), value: true });
    bus.emit(EngineEvent::FlagChanged { key: "c".into(), value: true });
    bus.dispatch();

    assert_eq!(*keys.borrow(), vec!["a", "b", "c"]);
}

#[test]
fn same_priority_handlers_fire_in_registration_order() {
    let mut bus = EventBus::new();
    let order = Rc::new(RefCell::new(Vec::new()));

    let o1 = order.clone();
    bus.subscribe(EventPriority::Plugin, move |_: &EngineEvent| {
        o1.borrow_mut().push("first");
        EventResult::Continue
    });

    let o2 = order.clone();
    bus.subscribe(EventPriority::Plugin, move |_: &EngineEvent| {
        o2.borrow_mut().push("second");
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged { key: "x".into(), value: true });
    bus.dispatch();

    assert_eq!(*order.borrow(), vec!["first", "second"]);
}

#[test]
fn dispatch_clears_queue() {
    let mut bus = EventBus::new();
    let count = Rc::new(RefCell::new(0u32));
    let count_clone = count.clone();

    bus.subscribe(EventPriority::System, move |_: &EngineEvent| {
        *count_clone.borrow_mut() += 1;
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged { key: "x".into(), value: true });
    bus.dispatch();
    bus.dispatch(); // Second dispatch should do nothing

    assert_eq!(*count.borrow(), 1);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_core`
Expected: Compilation errors — events module not implemented.

- [ ] **Step 3: Implement the event bus**

```rust
// crates/virelai_core/src/events.rs
use std::collections::VecDeque;

/// Engine events — the typed messages that flow through the event bus.
/// This enum will grow as subsystems are added.
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// A game flag was set or cleared.
    FlagChanged { key: String, value: bool },
    /// Engine is shutting down.
    Shutdown,
    /// Custom event for plugins/scripts.
    Custom { name: String, data: String },
}

/// Result returned by event handlers to control propagation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventResult {
    /// Allow the event to continue to lower-priority handlers.
    Continue,
    /// Stop propagation — no lower-priority handlers will see this event.
    Consumed,
}

/// Priority levels for event handlers. Higher priority dispatches first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventPriority {
    /// Engine internals — highest priority.
    System = 0,
    /// Native plugins.
    Plugin = 1,
    /// Python script handlers — lowest priority.
    Script = 2,
}

type HandlerFn = Box<dyn FnMut(&EngineEvent) -> EventResult>;

struct Handler {
    priority: EventPriority,
    callback: HandlerFn,
    /// Registration order for stable sort within a priority level.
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

    /// Register a handler at the given priority level.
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
        // Sort by priority first, then registration order within same priority.
        self.handlers.sort_by(|a, b| {
            a.priority.cmp(&b.priority).then(a.order.cmp(&b.order))
        });
    }

    /// Queue an event for dispatch.
    pub fn emit(&mut self, event: EngineEvent) {
        self.queue.push_back(event);
    }

    /// Dispatch all queued events to handlers in priority order.
    /// Events emitted during dispatch are NOT dispatched until the next call.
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

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_core`
Expected: All tests pass (types + events).

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_core/src/events.rs crates/virelai_core/tests/events_test.rs
git commit -m "feat(core): add typed event bus with priority dispatch and consumption"
```

---

### Task 5: Input State (virelai_input::input_state)

**Files:**
- Create: `crates/virelai_input/src/input_state.rs`
- Test: `crates/virelai_input/tests/input_state_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_input/tests/input_state_test.rs
use virelai_input::input_state::*;
use virelai_core::types::Vector2;

#[test]
fn key_not_pressed_by_default() {
    let state = InputState::new();
    assert!(!state.is_key_down(KeyCode::Space));
    assert!(!state.is_key_pressed(KeyCode::Space));
}

#[test]
fn key_down_after_press() {
    let mut state = InputState::new();
    state.set_key_down(KeyCode::Space, true);
    assert!(state.is_key_down(KeyCode::Space));
}

#[test]
fn key_pressed_only_on_first_frame() {
    let mut state = InputState::new();
    state.set_key_down(KeyCode::Space, true);
    assert!(state.is_key_pressed(KeyCode::Space));

    state.end_frame();
    // Key is still held but not "just pressed"
    assert!(state.is_key_down(KeyCode::Space));
    assert!(!state.is_key_pressed(KeyCode::Space));
}

#[test]
fn key_released_detection() {
    let mut state = InputState::new();
    state.set_key_down(KeyCode::Space, true);
    state.end_frame();
    state.set_key_down(KeyCode::Space, false);
    assert!(state.is_key_released(KeyCode::Space));
}

#[test]
fn mouse_position_tracking() {
    let mut state = InputState::new();
    state.set_mouse_position(Vector2::new(100.0, 200.0));
    assert_eq!(state.mouse_position(), Vector2::new(100.0, 200.0));
}

#[test]
fn mouse_button_tracking() {
    let mut state = InputState::new();
    state.set_mouse_button(MouseButton::Left, true);
    assert!(state.is_mouse_down(MouseButton::Left));
    assert!(state.is_mouse_pressed(MouseButton::Left));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_input`
Expected: Compilation errors.

- [ ] **Step 3: Implement InputState**

```rust
// crates/virelai_input/src/input_state.rs
use std::collections::HashSet;
use virelai_core::types::Vector2;

/// Keyboard key codes — mirrors winit's KeyCode for the keys we care about.
/// We define our own so virelai_core doesn't depend on winit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    Space, Escape, Enter, Tab,
    ArrowUp, ArrowDown, ArrowLeft, ArrowRight,
    KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ,
    KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT,
    KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
    Digit0, Digit1, Digit2, Digit3, Digit4,
    Digit5, Digit6, Digit7, Digit8, Digit9,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    Backquote,
    LeftShift, RightShift, LeftControl, RightControl,
}

/// Mouse buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// Tracks keyboard, mouse, and (later) controller state per frame.
pub struct InputState {
    keys_down: HashSet<KeyCode>,
    keys_pressed: HashSet<KeyCode>,
    keys_released: HashSet<KeyCode>,
    mouse_buttons_down: HashSet<MouseButton>,
    mouse_buttons_pressed: HashSet<MouseButton>,
    mouse_buttons_released: HashSet<MouseButton>,
    mouse_pos: Vector2,
}

impl InputState {
    pub fn new() -> Self {
        Self {
            keys_down: HashSet::new(),
            keys_pressed: HashSet::new(),
            keys_released: HashSet::new(),
            mouse_buttons_down: HashSet::new(),
            mouse_buttons_pressed: HashSet::new(),
            mouse_buttons_released: HashSet::new(),
            mouse_pos: Vector2::ZERO,
        }
    }

    /// Call when a key is pressed or released.
    pub fn set_key_down(&mut self, key: KeyCode, down: bool) {
        if down {
            if self.keys_down.insert(key) {
                self.keys_pressed.insert(key);
            }
        } else {
            if self.keys_down.remove(&key) {
                self.keys_released.insert(key);
            }
        }
    }

    /// Is the key currently held?
    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.keys_down.contains(&key)
    }

    /// Was the key pressed this frame (just went down)?
    pub fn is_key_pressed(&self, key: KeyCode) -> bool {
        self.keys_pressed.contains(&key)
    }

    /// Was the key released this frame (just went up)?
    pub fn is_key_released(&self, key: KeyCode) -> bool {
        self.keys_released.contains(&key)
    }

    /// Update mouse position.
    pub fn set_mouse_position(&mut self, pos: Vector2) {
        self.mouse_pos = pos;
    }

    pub fn mouse_position(&self) -> Vector2 {
        self.mouse_pos
    }

    /// Call when a mouse button is pressed or released.
    pub fn set_mouse_button(&mut self, button: MouseButton, down: bool) {
        if down {
            if self.mouse_buttons_down.insert(button) {
                self.mouse_buttons_pressed.insert(button);
            }
        } else {
            if self.mouse_buttons_down.remove(&button) {
                self.mouse_buttons_released.insert(button);
            }
        }
    }

    pub fn is_mouse_down(&self, button: MouseButton) -> bool {
        self.mouse_buttons_down.contains(&button)
    }

    pub fn is_mouse_pressed(&self, button: MouseButton) -> bool {
        self.mouse_buttons_pressed.contains(&button)
    }

    pub fn is_mouse_released(&self, button: MouseButton) -> bool {
        self.mouse_buttons_released.contains(&button)
    }

    /// Call at the end of each frame to clear per-frame state.
    pub fn end_frame(&mut self) {
        self.keys_pressed.clear();
        self.keys_released.clear();
        self.mouse_buttons_pressed.clear();
        self.mouse_buttons_released.clear();
    }
}

impl Default for InputState {
    fn default() -> Self {
        Self::new()
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_input`
Expected: All tests pass.

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_input/src/input_state.rs crates/virelai_input/tests/input_state_test.rs
git commit -m "feat(input): add InputState with keyboard and mouse tracking"
```

---

### Task 6: Action Map (virelai_input::action_map)

**Files:**
- Create: `crates/virelai_input/src/action_map.rs`
- Test: `crates/virelai_input/tests/action_map_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_input/tests/action_map_test.rs
use virelai_input::action_map::*;
use virelai_input::input_state::*;

#[test]
fn action_maps_to_key() {
    let mut map = ActionMap::new();
    map.bind("interact", InputBinding::Key(KeyCode::Space));

    let mut input = InputState::new();
    input.set_key_down(KeyCode::Space, true);

    assert!(map.is_action_pressed("interact", &input));
}

#[test]
fn action_maps_to_mouse_button() {
    let mut map = ActionMap::new();
    map.bind("interact", InputBinding::Mouse(MouseButton::Left));

    let mut input = InputState::new();
    input.set_mouse_button(MouseButton::Left, true);

    assert!(map.is_action_pressed("interact", &input));
}

#[test]
fn unbound_action_is_never_pressed() {
    let map = ActionMap::new();
    let input = InputState::new();
    assert!(!map.is_action_pressed("nonexistent", &input));
}

#[test]
fn multiple_bindings_for_same_action() {
    let mut map = ActionMap::new();
    map.bind("interact", InputBinding::Key(KeyCode::Space));
    map.bind("interact", InputBinding::Mouse(MouseButton::Left));

    let mut input = InputState::new();
    input.set_mouse_button(MouseButton::Left, true);

    assert!(map.is_action_pressed("interact", &input));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_input`
Expected: Compilation errors.

- [ ] **Step 3: Implement ActionMap**

```rust
// crates/virelai_input/src/action_map.rs
use std::collections::HashMap;
use crate::input_state::{InputState, KeyCode, MouseButton};

/// An input binding — what physical input triggers an action.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InputBinding {
    Key(KeyCode),
    Mouse(MouseButton),
}

/// Maps named actions to input bindings. Supports multiple bindings per action.
pub struct ActionMap {
    bindings: HashMap<String, Vec<InputBinding>>,
}

impl ActionMap {
    pub fn new() -> Self {
        Self {
            bindings: HashMap::new(),
        }
    }

    /// Bind a named action to an input.
    pub fn bind(&mut self, action: &str, binding: InputBinding) {
        self.bindings
            .entry(action.to_string())
            .or_default()
            .push(binding);
    }

    /// Is the action currently triggered (just pressed this frame)?
    pub fn is_action_pressed(&self, action: &str, input: &InputState) -> bool {
        let Some(bindings) = self.bindings.get(action) else {
            return false;
        };
        bindings.iter().any(|b| match b {
            InputBinding::Key(key) => input.is_key_pressed(*key),
            InputBinding::Mouse(btn) => input.is_mouse_pressed(*btn),
        })
    }

    /// Is the action currently held down?
    pub fn is_action_down(&self, action: &str, input: &InputState) -> bool {
        let Some(bindings) = self.bindings.get(action) else {
            return false;
        };
        bindings.iter().any(|b| match b {
            InputBinding::Key(key) => input.is_key_down(*key),
            InputBinding::Mouse(btn) => input.is_mouse_down(*btn),
        })
    }
}

impl Default for ActionMap {
    fn default() -> Self {
        Self::new()
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_input`
Expected: All tests pass.

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_input/src/action_map.rs crates/virelai_input/tests/action_map_test.rs
git commit -m "feat(input): add ActionMap for named action-to-input bindings"
```

---

### Task 7: Window Creation (virelai_render::window)

**Files:**
- Create: `crates/virelai_render/src/window.rs`

Note: Window creation involves GPU initialization and cannot be unit-tested without a display. This task is integration-tested via Task 9 (game loop).

- [ ] **Step 1: Implement window module**

```rust
// crates/virelai_render/src/window.rs
use virelai_core::{VirelaiError, VirelaiResult};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

/// Configuration for creating the engine window.
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "Virelai Engine".to_string(),
            width: 1280,
            height: 720,
            resizable: true,
        }
    }
}

/// Creates the winit event loop. Call this once at startup.
pub fn create_event_loop() -> VirelaiResult<EventLoop<()>> {
    EventLoop::new().map_err(|e| VirelaiError::Render(format!("Failed to create event loop: {e}")))
}

/// Creates a window on the given event loop.
pub fn create_window(event_loop: &ActiveEventLoop, config: &WindowConfig) -> VirelaiResult<Window> {
    let attrs = Window::default_attributes()
        .with_title(&config.title)
        .with_inner_size(PhysicalSize::new(config.width, config.height))
        .with_resizable(config.resizable);

    event_loop
        .create_window(attrs)
        .map_err(|e| VirelaiError::Render(format!("Failed to create window: {e}")))
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build -p virelai_render`
Expected: Compiles with no errors.

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_render/src/window.rs
git commit -m "feat(render): add window creation with winit"
```

---

### Task 8: wgpu Renderer (virelai_render::renderer)

**Files:**
- Create: `crates/virelai_render/src/renderer.rs`

Note: The renderer requires a GPU surface and cannot be unit-tested. Integration tested via Task 9.

- [ ] **Step 1: Implement renderer**

```rust
// crates/virelai_render/src/renderer.rs
use virelai_core::{Color, VirelaiError, VirelaiResult};
use wgpu::{
    Device, DeviceDescriptor, Instance, InstanceDescriptor, Queue, RenderPassColorAttachment,
    RenderPassDescriptor, Surface, SurfaceConfiguration, TextureUsages, TextureViewDescriptor,
};
use winit::window::Window;
use std::sync::Arc;

/// The core wgpu renderer. Manages GPU device, surface, and frame lifecycle.
pub struct Renderer {
    device: Device,
    queue: Queue,
    surface: Surface<'static>,
    surface_config: SurfaceConfiguration,
    clear_color: Color,
}

impl Renderer {
    /// Initialize wgpu and create a renderer for the given window.
    pub async fn new(window: Arc<Window>, clear_color: Color) -> VirelaiResult<Self> {
        let size = window.inner_size();

        let instance = Instance::new(InstanceDescriptor::default());

        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| VirelaiError::Render(format!("Failed to create surface: {e}")))?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or_else(|| VirelaiError::Render("No suitable GPU adapter found".into()))?;

        log::info!("Using GPU adapter: {:?}", adapter.get_info().name);

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor::default())
            .await
            .map_err(|e| VirelaiError::Render(format!("Failed to create device: {e}")))?;

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let surface_config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &surface_config);

        Ok(Self {
            device,
            queue,
            surface,
            surface_config,
            clear_color,
        })
    }

    /// Handle window resize.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.surface_config.width = width;
            self.surface_config.height = height;
            self.surface.configure(&self.device, &self.surface_config);
            log::debug!("Resized to {width}x{height}");
        }
    }

    /// Set the clear color.
    pub fn set_clear_color(&mut self, color: Color) {
        self.clear_color = color;
    }

    /// Render a frame (currently just clears to the clear color).
    pub fn render(&self) -> VirelaiResult<()> {
        let output = self
            .surface
            .get_current_texture()
            .map_err(|e| VirelaiError::Render(format!("Failed to get surface texture: {e}")))?;

        let view = output.texture.create_view(&TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("virelai_frame_encoder"),
            });

        {
            let _render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("virelai_clear_pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: self.clear_color.r as f64,
                            g: self.clear_color.g as f64,
                            b: self.clear_color.b as f64,
                            a: self.clear_color.a as f64,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build -p virelai_render`
Expected: Compiles with no errors.

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_render/src/renderer.rs
git commit -m "feat(render): add wgpu renderer with clear-color frame rendering"
```

---

### Task 9: Game Loop — Wire It All Together

**Files:**
- Modify: `src/main.rs`

This is the integration test for the whole foundation. The game loop:
1. Creates a window
2. Initializes the wgpu renderer
3. Handles input via winit events → InputState
4. Emits events through the EventBus
5. Renders a frame (clear color)
6. Closes cleanly on Escape

- [ ] **Step 1: Implement the game loop**

```rust
// src/main.rs
use std::sync::Arc;
use virelai_core::events::{EngineEvent, EventBus, EventPriority, EventResult};
use virelai_core::Color;
use virelai_input::input_state::{InputState, KeyCode, MouseButton};
use virelai_render::renderer::Renderer;
use virelai_render::window::{self, WindowConfig};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

struct App {
    config: WindowConfig,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    input: InputState,
    event_bus: EventBus,
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        let mut event_bus = EventBus::new();

        // Example system-level handler: log flag changes
        event_bus.subscribe(EventPriority::System, |event: &EngineEvent| {
            match event {
                EngineEvent::FlagChanged { key, value } => {
                    log::info!("Flag '{key}' = {value}");
                }
                EngineEvent::Shutdown => {
                    log::info!("Shutdown event received");
                }
                _ => {}
            }
            EventResult::Continue
        });

        Self {
            config: WindowConfig::default(),
            window: None,
            renderer: None,
            input: InputState::new(),
            event_bus,
            should_quit: false,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let win = window::create_window(event_loop, &self.config)
            .expect("Failed to create window");
        let win = Arc::new(win);
        self.window = Some(win.clone());

        let renderer = pollster::block_on(Renderer::new(
            win,
            Color::new(0.05, 0.05, 0.12, 1.0), // Dark blue-black
        ))
        .expect("Failed to create renderer");
        self.renderer = Some(renderer);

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
                self.input.set_mouse_position(virelai_core::Vector2::new(
                    position.x as f32,
                    position.y as f32,
                ));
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
                // --- UPDATE ---
                if self.input.is_key_pressed(KeyCode::Escape) {
                    self.event_bus.emit(EngineEvent::Shutdown);
                    self.should_quit = true;
                }

                // Dispatch any queued events
                self.event_bus.dispatch();

                // --- RENDER ---
                if let Some(renderer) = &self.renderer {
                    if let Err(e) = renderer.render() {
                        log::error!("Render error: {e}");
                    }
                }

                // --- END FRAME ---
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

/// Map winit key codes to our engine key codes.
/// NOTE: Phase 1 maps only a subset of keys. Expand as needed in later phases.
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
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info"),
    )
    .init();

    log::info!("Virelai Engine v{}", env!("CARGO_PKG_VERSION"));

    let event_loop = window::create_event_loop().expect("Failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new();
    event_loop.run_app(&mut app).expect("Event loop error");

    log::info!("Virelai Engine shut down cleanly");
}
```

- [ ] **Step 2: Add pollster dependency for blocking async**

Add to workspace root `Cargo.toml` under `[workspace.dependencies]`:
```toml
pollster = "0.4"
```

Add to root `[dependencies]`:
```toml
pollster.workspace = true
```

- [ ] **Step 3: Build and run**

Run: `cargo run`
Expected: A 1280x720 window opens with a dark blue-black background. Press Escape or click the X to close. Console shows "Virelai Engine v0.1.0" and "Window and renderer initialized".

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "feat: wire up game loop with window, renderer, and input handling

Window opens with wgpu rendering, keyboard/mouse input flows through
InputState, events dispatch through EventBus. Escape or close button
triggers clean shutdown."
```

---

### Task 10: Run All Tests & Final Verification

- [ ] **Step 1: Run all workspace tests**

Run: `cargo test --workspace`
Expected: All tests pass (types, events, input_state, action_map).

- [ ] **Step 2: Run clippy**

Run: `cargo clippy --workspace -- -D warnings`
Expected: No warnings.

- [ ] **Step 3: Fix any clippy warnings and commit**

```bash
git add -A
git commit -m "chore: fix clippy warnings"
```

(Only if there were warnings to fix.)

- [ ] **Step 4: Run the engine one more time**

Run: `cargo run`
Expected: Window opens, renders dark background, responds to mouse movement and keyboard, closes on Escape. Console shows clean startup and shutdown messages.

---

## Summary

After completing all 10 tasks, you will have:

- **Cargo workspace** with 3 crates + root binary
- **virelai_core:** Vector2, Color, Rect, EntityId types. Typed EventBus with priority dispatch and consumption. VirelaiError with Result alias.
- **virelai_input:** InputState tracking keyboard/mouse per-frame state (down, pressed, released). ActionMap binding named actions to inputs.
- **virelai_render:** wgpu-powered window creation and renderer that clears to a configured color.
- **Game loop:** winit ApplicationHandler wiring input → event bus → render → frame end.
- **18 unit tests** covering types, events, input state, and action map.

This foundation supports Phase 2 (rendering sprites and layers on the wgpu surface).
