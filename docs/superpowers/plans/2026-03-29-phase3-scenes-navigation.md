# Phase 3: Scenes & Navigation — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Load room definitions from RON files, implement walk areas with A* pathfinding, click-to-walk navigation, hotspot interaction, scene transitions between rooms, and background music playback.

**Architecture:** New `virelai_scene` crate handles room data (RON deserialization via serde), polygon-based walk areas, grid-based A* pathfinding, path following, hotspot hit detection, and scene management. New `virelai_audio` crate wraps `kira` for music playback and crossfade. The game loop converts screen-space clicks to world-space via camera, pathfinds, and smoothly walks the character. Hotspot hover displays names in the window title (no text rendering yet). Exit regions trigger room transitions with fade.

**Tech Stack:** Rust 2021, `serde` + `ron` (data serialization), `kira` (audio), existing wgpu renderer from Phase 2.

---

## File Structure

```
crates/
  virelai_scene/
    Cargo.toml
    src/
      lib.rs                # Re-exports
      room.rs               # RoomDef, LayerDef, etc. — RON deserialization
      polygon.rs            # Polygon, point-in-polygon, bounding box
      walkgrid.rs           # WalkGrid, grid-based A* pathfinding
      path_follower.rs      # PathFollower — smooth movement along waypoints
      hotspot.rs            # Hotspot, HotspotMap — hit detection
      scene_manager.rs      # SceneManager — load rooms, current room, transitions
    tests/
      room_test.rs
      polygon_test.rs
      walkgrid_test.rs
      path_follower_test.rs
      hotspot_test.rs
      scene_manager_test.rs
  virelai_audio/
    Cargo.toml
    src/
      lib.rs
      engine.rs             # AudioEngine — kira wrapper for music
  virelai_render/
    src/
      renderer.rs           # Add clear_textures() method for room transitions
test_rooms/
  tavern.ron                # Test room: walk area, hotspots, exit to street
  street.ron                # Test room: walk area, hotspot, exit to tavern
src/
  main.rs                   # Rewrite: scene-driven game loop with click-to-walk
```

---

### Task 1: Crate Setup & Dependencies

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Create: `crates/virelai_scene/Cargo.toml`
- Create: `crates/virelai_scene/src/lib.rs`
- Create: `crates/virelai_audio/Cargo.toml`
- Create: `crates/virelai_audio/src/lib.rs`

- [ ] **Step 1: Add new crates and dependencies to workspace**

Add to root `Cargo.toml`:
```toml
# [workspace] members — add:
"crates/virelai_scene",
"crates/virelai_audio",

# [workspace.dependencies] — add:
virelai_scene = { path = "crates/virelai_scene" }
virelai_audio = { path = "crates/virelai_audio" }
serde = { version = "1", features = ["derive"] }
ron = "0.8"
kira = "0.12"

# Root [dependencies] — add:
virelai_scene = { workspace = true }
virelai_audio = { workspace = true }
```

- [ ] **Step 2: Create virelai_scene crate**

```toml
# crates/virelai_scene/Cargo.toml
[package]
name = "virelai_scene"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
serde.workspace = true
ron.workspace = true
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_scene/src/lib.rs
pub mod room;
pub mod polygon;
pub mod walkgrid;
pub mod path_follower;
pub mod hotspot;
pub mod scene_manager;
```

Create empty stub files for all 6 modules.

- [ ] **Step 3: Create virelai_audio crate**

```toml
# crates/virelai_audio/Cargo.toml
[package]
name = "virelai_audio"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
kira = { workspace = true }
log.workspace = true
```

```rust
// crates/virelai_audio/src/lib.rs
pub mod engine;
```

Create empty `crates/virelai_audio/src/engine.rs`.

- [ ] **Step 4: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles

NOTE: kira 0.12.0 is the latest version as of 2026-04-12. It uses `DefaultBackend` (no explicit feature flags needed). If kira requires specific system dependencies (e.g., ALSA on Linux), note the error and install them.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml crates/virelai_scene/ crates/virelai_audio/
git commit -m "feat: scaffold virelai_scene and virelai_audio crates with dependencies"
```

---

### Task 2: Room Data Types & RON Deserialization (TDD)

**Files:**
- Modify: `crates/virelai_scene/src/room.rs`
- Create: `crates/virelai_scene/tests/room_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_scene/tests/room_test.rs
use virelai_scene::room::{RoomDef, ExitDef, HotspotDef, WalkAreaDef};

const SAMPLE_ROOM: &str = r#"(
    id: "tavern",
    background_color: (0.3, 0.2, 0.15, 1.0),
    layers: [],
    walk_areas: [
        (
            id: "main",
            polygon: [(100.0, 400.0), (700.0, 400.0), (700.0, 600.0), (100.0, 600.0)],
        ),
    ],
    walkbehinds: [],
    hotspots: [
        (
            id: "barrel",
            name: "Old Barrel",
            region: (200.0, 350.0, 80.0, 100.0),
            walk_to: Some((240.0, 450.0)),
            actions: {"look": "A dusty old barrel."},
        ),
    ],
    exits: [
        (
            id: "to_street",
            target_room: "street",
            region: (700.0, 400.0, 50.0, 200.0),
            transition: "fade",
        ),
    ],
    music: None,
)"#;

#[test]
fn parse_room_from_ron() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).expect("Failed to parse RON");
    assert_eq!(room.id, "tavern");
}

#[test]
fn room_has_background_color() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    assert!((room.background_color.0 - 0.3).abs() < 0.01);
}

#[test]
fn room_has_walk_area() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    assert_eq!(room.walk_areas.len(), 1);
    assert_eq!(room.walk_areas[0].id, "main");
    assert_eq!(room.walk_areas[0].polygon.len(), 4);
}

#[test]
fn room_has_hotspot() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    assert_eq!(room.hotspots.len(), 1);
    assert_eq!(room.hotspots[0].id, "barrel");
    assert_eq!(room.hotspots[0].name, "Old Barrel");
    assert_eq!(room.hotspots[0].walk_to, Some((240.0, 450.0)));
}

#[test]
fn hotspot_has_actions() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    let hotspot = &room.hotspots[0];
    assert_eq!(hotspot.actions.get("look").unwrap(), "A dusty old barrel.");
}

#[test]
fn room_has_exit() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    assert_eq!(room.exits.len(), 1);
    assert_eq!(room.exits[0].target_room, "street");
    assert_eq!(room.exits[0].transition, "fade");
}

#[test]
fn room_music_is_optional() {
    let room: RoomDef = ron::from_str(SAMPLE_ROOM).unwrap();
    assert!(room.music.is_none());
}

#[test]
fn room_with_music() {
    let ron = r#"(
        id: "bar",
        background_color: (0.0, 0.0, 0.0, 1.0),
        layers: [],
        walk_areas: [],
        walkbehinds: [],
        hotspots: [],
        exits: [],
        music: Some("bar_theme.ogg"),
    )"#;
    let room: RoomDef = ron::from_str(ron).unwrap();
    assert_eq!(room.music.as_deref(), Some("bar_theme.ogg"));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_scene --test room_test`
Expected: FAIL — types not found

- [ ] **Step 3: Implement room data types**

```rust
// crates/virelai_scene/src/room.rs
use serde::Deserialize;
use std::collections::HashMap;

/// A room definition loaded from a RON file.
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
    pub region: (f32, f32, f32, f32), // x, y, width, height
    pub walk_to: Option<(f32, f32)>,
    pub actions: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExitDef {
    pub id: String,
    pub target_room: String,
    pub region: (f32, f32, f32, f32), // x, y, width, height
    pub transition: String,
}

impl RoomDef {
    /// Load a room from a RON string.
    pub fn from_ron(ron_str: &str) -> Result<Self, String> {
        ron::from_str(ron_str).map_err(|e| format!("Failed to parse room RON: {e}"))
    }

    /// Load a room from a RON file.
    pub fn from_file(path: &std::path::Path) -> Result<Self, String> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        Self::from_ron(&contents)
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_scene --test room_test -v`
Expected: all 8 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_scene/src/room.rs crates/virelai_scene/tests/room_test.rs
git commit -m "feat(scene): add RoomDef with RON deserialization for rooms, hotspots, exits"
```

---

### Task 3: Polygon & Point-in-Polygon (TDD)

**Files:**
- Modify: `crates/virelai_scene/src/polygon.rs`
- Create: `crates/virelai_scene/tests/polygon_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_scene/tests/polygon_test.rs
use virelai_core::Vector2;
use virelai_scene::polygon::Polygon;

#[test]
fn create_polygon_from_points() {
    let poly = Polygon::new(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(100.0, 0.0),
        Vector2::new(100.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert_eq!(poly.vertex_count(), 4);
}

#[test]
fn point_inside_square() {
    let poly = Polygon::new(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(100.0, 0.0),
        Vector2::new(100.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert!(poly.contains(Vector2::new(50.0, 50.0)));
}

#[test]
fn point_outside_square() {
    let poly = Polygon::new(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(100.0, 0.0),
        Vector2::new(100.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert!(!poly.contains(Vector2::new(150.0, 50.0)));
    assert!(!poly.contains(Vector2::new(50.0, -10.0)));
}

#[test]
fn point_inside_triangle() {
    let poly = Polygon::new(vec![
        Vector2::new(50.0, 0.0),
        Vector2::new(100.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert!(poly.contains(Vector2::new(50.0, 60.0)));
}

#[test]
fn point_outside_triangle() {
    let poly = Polygon::new(vec![
        Vector2::new(50.0, 0.0),
        Vector2::new(100.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert!(!poly.contains(Vector2::new(10.0, 10.0)));
}

#[test]
fn point_inside_concave_l_shape() {
    // L-shaped polygon
    let poly = Polygon::new(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(100.0, 0.0),
        Vector2::new(100.0, 50.0),
        Vector2::new(50.0, 50.0),
        Vector2::new(50.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert!(poly.contains(Vector2::new(25.0, 75.0)));  // in the lower arm
    assert!(poly.contains(Vector2::new(75.0, 25.0)));  // in the upper arm
    assert!(!poly.contains(Vector2::new(75.0, 75.0))); // in the concave cutout
}

#[test]
fn bounding_box() {
    let poly = Polygon::new(vec![
        Vector2::new(10.0, 20.0),
        Vector2::new(110.0, 20.0),
        Vector2::new(110.0, 120.0),
        Vector2::new(10.0, 120.0),
    ]);
    let bb = poly.bounding_box();
    assert!((bb.x - 10.0).abs() < 0.001);
    assert!((bb.y - 20.0).abs() < 0.001);
    assert!((bb.width - 100.0).abs() < 0.001);
    assert!((bb.height - 100.0).abs() < 0.001);
}

#[test]
fn from_tuples() {
    let poly = Polygon::from_tuples(&[(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)]);
    assert_eq!(poly.vertex_count(), 4);
    assert!(poly.contains(Vector2::new(50.0, 50.0)));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_scene --test polygon_test`
Expected: FAIL

- [ ] **Step 3: Implement Polygon**

```rust
// crates/virelai_scene/src/polygon.rs
use virelai_core::{Rect, Vector2};

/// A 2D polygon defined by an ordered list of vertices.
pub struct Polygon {
    vertices: Vec<Vector2>,
}

impl Polygon {
    pub fn new(vertices: Vec<Vector2>) -> Self {
        Self { vertices }
    }

    /// Create a polygon from a slice of (x, y) tuples.
    pub fn from_tuples(tuples: &[(f32, f32)]) -> Self {
        Self {
            vertices: tuples.iter().map(|&(x, y)| Vector2::new(x, y)).collect(),
        }
    }

    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    pub fn vertices(&self) -> &[Vector2] {
        &self.vertices
    }

    /// Test if a point is inside the polygon using ray casting.
    pub fn contains(&self, point: Vector2) -> bool {
        let n = self.vertices.len();
        if n < 3 {
            return false;
        }
        let mut inside = false;
        let mut j = n - 1;
        for i in 0..n {
            let vi = self.vertices[i];
            let vj = self.vertices[j];
            if ((vi.y > point.y) != (vj.y > point.y))
                && (point.x < (vj.x - vi.x) * (point.y - vi.y) / (vj.y - vi.y) + vi.x)
            {
                inside = !inside;
            }
            j = i;
        }
        inside
    }

    /// Compute the axis-aligned bounding box.
    pub fn bounding_box(&self) -> Rect {
        if self.vertices.is_empty() {
            return Rect::new(0.0, 0.0, 0.0, 0.0);
        }
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        for v in &self.vertices {
            min_x = min_x.min(v.x);
            min_y = min_y.min(v.y);
            max_x = max_x.max(v.x);
            max_y = max_y.max(v.y);
        }
        Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_scene --test polygon_test -v`
Expected: all 8 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_scene/src/polygon.rs crates/virelai_scene/tests/polygon_test.rs
git commit -m "feat(scene): add Polygon with ray-casting point-in-polygon test"
```

---

### Task 4: WalkGrid & A* Pathfinding (TDD)

**Files:**
- Modify: `crates/virelai_scene/src/walkgrid.rs`
- Create: `crates/virelai_scene/tests/walkgrid_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_scene/tests/walkgrid_test.rs
use virelai_core::Vector2;
use virelai_scene::polygon::Polygon;
use virelai_scene::walkgrid::WalkGrid;

#[test]
fn create_grid_manually() {
    let grid = WalkGrid::new(10, 10, 8.0, Vector2::ZERO);
    assert!(grid.is_walkable(0, 0));
    assert!(grid.is_walkable(9, 9));
    assert!(!grid.is_walkable(10, 10)); // out of bounds
}

#[test]
fn set_walkable() {
    let mut grid = WalkGrid::new(10, 10, 8.0, Vector2::ZERO);
    grid.set_walkable(5, 5, false);
    assert!(!grid.is_walkable(5, 5));
    assert!(grid.is_walkable(5, 4));
}

#[test]
fn from_polygon_marks_interior_cells() {
    let poly = Polygon::new(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(80.0, 0.0),
        Vector2::new(80.0, 80.0),
        Vector2::new(0.0, 80.0),
    ]);
    let grid = WalkGrid::from_polygon(&poly, 8.0);
    // Center should be walkable
    assert!(grid.is_walkable(5, 5));
}

#[test]
fn straight_line_path() {
    let mut grid = WalkGrid::new(10, 10, 10.0, Vector2::ZERO);
    // All cells walkable by default
    let path = grid.find_path(Vector2::new(5.0, 5.0), Vector2::new(85.0, 5.0));
    assert!(path.is_some());
    let path = path.unwrap();
    assert!(!path.is_empty());
    // Last waypoint should be near the destination
    let last = path.last().unwrap();
    assert!((last.x - 85.0).abs() < 15.0);
}

#[test]
fn path_around_obstacle() {
    let mut grid = WalkGrid::new(10, 10, 10.0, Vector2::ZERO);
    // Create a wall at column 5, rows 2-7
    for y in 2..8 {
        grid.set_walkable(5, y, false);
    }
    let path = grid.find_path(Vector2::new(35.0, 45.0), Vector2::new(75.0, 45.0));
    assert!(path.is_some());
    let path = path.unwrap();
    // Path should go around the wall — should have more than 2 waypoints
    assert!(path.len() > 2, "path should navigate around wall, got {} waypoints", path.len());
}

#[test]
fn no_path_when_blocked() {
    let mut grid = WalkGrid::new(10, 10, 10.0, Vector2::ZERO);
    // Complete wall across the grid
    for x in 0..10 {
        grid.set_walkable(x, 5, false);
    }
    let path = grid.find_path(Vector2::new(45.0, 25.0), Vector2::new(45.0, 75.0));
    assert!(path.is_none());
}

#[test]
fn no_path_to_unwalkable_cell() {
    let mut grid = WalkGrid::new(10, 10, 10.0, Vector2::ZERO);
    grid.set_walkable(9, 9, false);
    let path = grid.find_path(Vector2::new(5.0, 5.0), Vector2::new(95.0, 95.0));
    assert!(path.is_none());
}

#[test]
fn path_to_same_cell() {
    let grid = WalkGrid::new(10, 10, 10.0, Vector2::ZERO);
    let path = grid.find_path(Vector2::new(15.0, 15.0), Vector2::new(18.0, 18.0));
    assert!(path.is_some());
    let path = path.unwrap();
    assert_eq!(path.len(), 1); // just the destination
}

#[test]
fn grid_dimensions() {
    let grid = WalkGrid::new(20, 15, 8.0, Vector2::new(10.0, 20.0));
    assert_eq!(grid.width(), 20);
    assert_eq!(grid.height(), 15);
    assert!((grid.cell_size() - 8.0).abs() < 0.001);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_scene --test walkgrid_test`
Expected: FAIL

- [ ] **Step 3: Implement WalkGrid with A***

```rust
// crates/virelai_scene/src/walkgrid.rs
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use virelai_core::Vector2;
use crate::polygon::Polygon;

/// A grid-based navigation mesh for A* pathfinding.
pub struct WalkGrid {
    w: usize,
    h: usize,
    cell_size: f32,
    origin: Vector2,
    walkable: Vec<bool>,
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct AStarNode {
    f_cost: u32,
    g_cost: u32,
    x: usize,
    y: usize,
}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f_cost.cmp(&self.f_cost)
            .then_with(|| other.g_cost.cmp(&self.g_cost))
    }
}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// 8-directional movement offsets.
const DIRS: [(i32, i32); 8] = [
    (-1, -1), (0, -1), (1, -1),
    (-1,  0),          (1,  0),
    (-1,  1), (0,  1), (1,  1),
];

impl WalkGrid {
    /// Create a grid where all cells are walkable by default.
    pub fn new(width: usize, height: usize, cell_size: f32, origin: Vector2) -> Self {
        Self {
            w: width,
            h: height,
            cell_size,
            origin,
            walkable: vec![true; width * height],
        }
    }

    /// Build a walk grid from a polygon. Cells whose center is inside the polygon are walkable.
    pub fn from_polygon(polygon: &Polygon, cell_size: f32) -> Self {
        let bb = polygon.bounding_box();
        let w = ((bb.width / cell_size).ceil() as usize).max(1);
        let h = ((bb.height / cell_size).ceil() as usize).max(1);
        let origin = Vector2::new(bb.x, bb.y);

        let mut grid = Self::new(w, h, cell_size, origin);
        for gy in 0..h {
            for gx in 0..w {
                let world = Vector2::new(
                    origin.x + (gx as f32 + 0.5) * cell_size,
                    origin.y + (gy as f32 + 0.5) * cell_size,
                );
                grid.set_walkable(gx, gy, polygon.contains(world));
            }
        }
        grid
    }

    pub fn width(&self) -> usize { self.w }
    pub fn height(&self) -> usize { self.h }
    pub fn cell_size(&self) -> f32 { self.cell_size }

    pub fn set_walkable(&mut self, x: usize, y: usize, walkable: bool) {
        if x < self.w && y < self.h {
            self.walkable[y * self.w + x] = walkable;
        }
    }

    pub fn is_walkable(&self, x: usize, y: usize) -> bool {
        x < self.w && y < self.h && self.walkable[y * self.w + x]
    }

    fn world_to_grid(&self, pos: Vector2) -> (usize, usize) {
        let gx = ((pos.x - self.origin.x) / self.cell_size).floor() as isize;
        let gy = ((pos.y - self.origin.y) / self.cell_size).floor() as isize;
        (
            (gx.max(0) as usize).min(self.w.saturating_sub(1)),
            (gy.max(0) as usize).min(self.h.saturating_sub(1)),
        )
    }

    fn grid_to_world(&self, x: usize, y: usize) -> Vector2 {
        Vector2::new(
            self.origin.x + (x as f32 + 0.5) * self.cell_size,
            self.origin.y + (y as f32 + 0.5) * self.cell_size,
        )
    }

    /// Find a path from `from` to `to` using A*. Returns waypoints in world space.
    pub fn find_path(&self, from: Vector2, to: Vector2) -> Option<Vec<Vector2>> {
        let (sx, sy) = self.world_to_grid(from);
        let (gx, gy) = self.world_to_grid(to);

        if !self.is_walkable(sx, sy) || !self.is_walkable(gx, gy) {
            return None;
        }

        // Same cell → go directly
        if sx == gx && sy == gy {
            return Some(vec![to]);
        }

        let size = self.w * self.h;
        let mut g_costs = vec![u32::MAX; size];
        let mut came_from: Vec<Option<(usize, usize)>> = vec![None; size];
        let mut open = BinaryHeap::new();

        g_costs[sy * self.w + sx] = 0;
        open.push(AStarNode {
            f_cost: octile_heuristic(sx, sy, gx, gy),
            g_cost: 0,
            x: sx,
            y: sy,
        });

        while let Some(current) = open.pop() {
            if current.x == gx && current.y == gy {
                // Reconstruct path
                let mut path = vec![to];
                let mut cx = gx;
                let mut cy = gy;
                while let Some((px, py)) = came_from[cy * self.w + cx] {
                    if px == sx && py == sy {
                        break;
                    }
                    path.push(self.grid_to_world(px, py));
                    cx = px;
                    cy = py;
                }
                path.reverse();
                return Some(path);
            }

            let idx = current.y * self.w + current.x;
            if current.g_cost > g_costs[idx] {
                continue;
            }

            for &(dx, dy) in &DIRS {
                let nx = current.x as i32 + dx;
                let ny = current.y as i32 + dy;
                if nx < 0 || ny < 0 {
                    continue;
                }
                let (nx, ny) = (nx as usize, ny as usize);
                if !self.is_walkable(nx, ny) {
                    continue;
                }

                // Prevent diagonal movement through walls
                if dx != 0 && dy != 0 {
                    if !self.is_walkable(current.x, ny)
                        || !self.is_walkable(nx, current.y)
                    {
                        continue;
                    }
                }

                let cost = if dx != 0 && dy != 0 { 14 } else { 10 };
                let new_g = current.g_cost + cost;
                let n_idx = ny * self.w + nx;

                if new_g < g_costs[n_idx] {
                    g_costs[n_idx] = new_g;
                    came_from[n_idx] = Some((current.x, current.y));
                    open.push(AStarNode {
                        f_cost: new_g + octile_heuristic(nx, ny, gx, gy),
                        g_cost: new_g,
                        x: nx,
                        y: ny,
                    });
                }
            }
        }

        None
    }
}

/// Octile distance heuristic for 8-directional grids.
fn octile_heuristic(ax: usize, ay: usize, bx: usize, by: usize) -> u32 {
    let dx = (ax as i32 - bx as i32).unsigned_abs();
    let dy = (ay as i32 - by as i32).unsigned_abs();
    let (min, max) = if dx < dy { (dx, dy) } else { (dy, dx) };
    max * 10 + min * 4
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_scene --test walkgrid_test -v`
Expected: all 9 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_scene/src/walkgrid.rs crates/virelai_scene/tests/walkgrid_test.rs
git commit -m "feat(scene): add WalkGrid with grid-based A* pathfinding"
```

---

### Task 5: PathFollower (TDD)

**Files:**
- Modify: `crates/virelai_scene/src/path_follower.rs`
- Create: `crates/virelai_scene/tests/path_follower_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_scene/tests/path_follower_test.rs
use virelai_core::Vector2;
use virelai_scene::path_follower::PathFollower;

#[test]
fn new_path_follower_not_finished() {
    let pf = PathFollower::new(
        vec![Vector2::new(100.0, 100.0)],
        200.0,
    );
    assert!(!pf.is_finished());
}

#[test]
fn empty_path_is_immediately_finished() {
    let pf = PathFollower::new(vec![], 200.0);
    assert!(pf.is_finished());
}

#[test]
fn current_target_is_first_waypoint() {
    let pf = PathFollower::new(
        vec![Vector2::new(100.0, 0.0), Vector2::new(200.0, 0.0)],
        200.0,
    );
    let target = pf.current_target().unwrap();
    assert_eq!(target, Vector2::new(100.0, 0.0));
}

#[test]
fn moves_toward_target() {
    let mut pf = PathFollower::new(
        vec![Vector2::new(100.0, 0.0)],
        200.0,
    );
    let (pos, done) = pf.update(Vector2::ZERO, 0.1); // move 20px
    assert!(!done);
    assert!(pos.x > 0.0, "should have moved right");
    assert!(pos.x < 100.0, "should not have reached target");
}

#[test]
fn reaches_waypoint_and_advances() {
    let mut pf = PathFollower::new(
        vec![Vector2::new(100.0, 0.0), Vector2::new(200.0, 0.0)],
        200.0,
    );
    let (pos, done) = pf.update(Vector2::ZERO, 0.5); // move 100px — reaches first waypoint
    assert!(!done);
    assert!((pos.x - 100.0).abs() < 1.0);
    // Current target should now be second waypoint
    assert_eq!(pf.current_target().unwrap(), Vector2::new(200.0, 0.0));
}

#[test]
fn finishes_at_last_waypoint() {
    let mut pf = PathFollower::new(
        vec![Vector2::new(50.0, 0.0)],
        200.0,
    );
    let (pos, done) = pf.update(Vector2::ZERO, 1.0); // move 200px — overshoots 50px target
    assert!(done);
    assert!((pos.x - 50.0).abs() < 0.001, "should snap to waypoint");
    assert!(pf.is_finished());
}

#[test]
fn diagonal_movement() {
    let mut pf = PathFollower::new(
        vec![Vector2::new(100.0, 100.0)],
        200.0,
    );
    let (pos, _) = pf.update(Vector2::ZERO, 0.1);
    // Should move diagonally (roughly equal x and y)
    assert!(pos.x > 0.0);
    assert!(pos.y > 0.0);
    assert!((pos.x - pos.y).abs() < 0.01, "should move at 45 degrees");
}

#[test]
fn update_after_finished_stays_put() {
    let mut pf = PathFollower::new(
        vec![Vector2::new(10.0, 0.0)],
        200.0,
    );
    let (pos, _) = pf.update(Vector2::ZERO, 1.0); // finish
    let (pos2, done) = pf.update(pos, 1.0); // update again
    assert!(done);
    assert_eq!(pos2, pos);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_scene --test path_follower_test`
Expected: FAIL

- [ ] **Step 3: Implement PathFollower**

```rust
// crates/virelai_scene/src/path_follower.rs
use virelai_core::Vector2;

/// Moves a position smoothly along a sequence of waypoints at a given speed.
pub struct PathFollower {
    waypoints: Vec<Vector2>,
    current_index: usize,
    speed: f32,
    finished: bool,
}

impl PathFollower {
    pub fn new(waypoints: Vec<Vector2>, speed: f32) -> Self {
        let finished = waypoints.is_empty();
        Self {
            waypoints,
            current_index: 0,
            speed,
            finished,
        }
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn current_target(&self) -> Option<Vector2> {
        if self.finished {
            None
        } else {
            self.waypoints.get(self.current_index).copied()
        }
    }

    /// Advance position toward the next waypoint. Returns (new_position, is_finished).
    pub fn update(&mut self, position: Vector2, dt: f32) -> (Vector2, bool) {
        if self.finished {
            return (position, true);
        }

        let target = self.waypoints[self.current_index];
        let to_target = target - position;
        let dist = to_target.length();
        let step = self.speed * dt;

        if step >= dist {
            // Reached this waypoint
            if self.current_index + 1 >= self.waypoints.len() {
                self.finished = true;
                return (target, true);
            }
            self.current_index += 1;
            return (target, false);
        }

        let dir = to_target.normalized();
        let new_pos = position + dir * step;
        (new_pos, false)
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_scene --test path_follower_test -v`
Expected: all 8 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_scene/src/path_follower.rs crates/virelai_scene/tests/path_follower_test.rs
git commit -m "feat(scene): add PathFollower for smooth waypoint-based movement"
```

---

### Task 6: Hotspot System (TDD)

**Files:**
- Modify: `crates/virelai_scene/src/hotspot.rs`
- Create: `crates/virelai_scene/tests/hotspot_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_scene/tests/hotspot_test.rs
use std::collections::HashMap;
use virelai_core::{Rect, Vector2};
use virelai_scene::hotspot::{Hotspot, HotspotMap};

fn test_hotspots() -> Vec<Hotspot> {
    vec![
        Hotspot {
            id: "door".to_string(),
            name: "Wooden Door".to_string(),
            region: Rect::new(100.0, 200.0, 80.0, 150.0),
            walk_to: Some(Vector2::new(140.0, 350.0)),
            actions: HashMap::from([
                ("look".to_string(), "A sturdy wooden door.".to_string()),
                ("interact".to_string(), "It's locked.".to_string()),
            ]),
        },
        Hotspot {
            id: "lamp".to_string(),
            name: "Oil Lamp".to_string(),
            region: Rect::new(300.0, 100.0, 40.0, 60.0),
            walk_to: None,
            actions: HashMap::from([
                ("look".to_string(), "A flickering lamp.".to_string()),
            ]),
        },
    ]
}

#[test]
fn create_hotspot_map() {
    let map = HotspotMap::new(test_hotspots());
    assert_eq!(map.len(), 2);
}

#[test]
fn hotspot_at_point_inside() {
    let map = HotspotMap::new(test_hotspots());
    let hit = map.hotspot_at(Vector2::new(140.0, 250.0));
    assert!(hit.is_some());
    assert_eq!(hit.unwrap().id, "door");
}

#[test]
fn hotspot_at_point_outside() {
    let map = HotspotMap::new(test_hotspots());
    let hit = map.hotspot_at(Vector2::new(500.0, 500.0));
    assert!(hit.is_none());
}

#[test]
fn hotspot_at_second_hotspot() {
    let map = HotspotMap::new(test_hotspots());
    let hit = map.hotspot_at(Vector2::new(320.0, 130.0));
    assert!(hit.is_some());
    assert_eq!(hit.unwrap().id, "lamp");
}

#[test]
fn hotspot_by_id() {
    let map = HotspotMap::new(test_hotspots());
    let hs = map.by_id("door");
    assert!(hs.is_some());
    assert_eq!(hs.unwrap().name, "Wooden Door");
}

#[test]
fn hotspot_by_id_missing() {
    let map = HotspotMap::new(test_hotspots());
    assert!(map.by_id("nonexistent").is_none());
}

#[test]
fn hotspot_action_lookup() {
    let map = HotspotMap::new(test_hotspots());
    let hs = map.by_id("door").unwrap();
    assert_eq!(hs.actions.get("interact").unwrap(), "It's locked.");
    assert!(hs.actions.get("use").is_none());
}

#[test]
fn hotspot_walk_to() {
    let map = HotspotMap::new(test_hotspots());
    let door = map.by_id("door").unwrap();
    assert_eq!(door.walk_to, Some(Vector2::new(140.0, 350.0)));
    let lamp = map.by_id("lamp").unwrap();
    assert_eq!(lamp.walk_to, None);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_scene --test hotspot_test`
Expected: FAIL

- [ ] **Step 3: Implement Hotspot and HotspotMap**

```rust
// crates/virelai_scene/src/hotspot.rs
use std::collections::HashMap;
use virelai_core::{Rect, Vector2};

/// An interactive region in a room.
pub struct Hotspot {
    pub id: String,
    pub name: String,
    pub region: Rect,
    pub walk_to: Option<Vector2>,
    pub actions: HashMap<String, String>,
}

/// Collection of hotspots with spatial and ID-based lookup.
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

    /// Find the first hotspot containing the given point.
    pub fn hotspot_at(&self, point: Vector2) -> Option<&Hotspot> {
        self.hotspots.iter().find(|hs| hs.region.contains(point))
    }

    /// Find a hotspot by its ID.
    pub fn by_id(&self, id: &str) -> Option<&Hotspot> {
        self.hotspots.iter().find(|hs| hs.id == id)
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_scene --test hotspot_test -v`
Expected: all 8 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_scene/src/hotspot.rs crates/virelai_scene/tests/hotspot_test.rs
git commit -m "feat(scene): add Hotspot and HotspotMap with spatial hit detection"
```

---

### Task 7: SceneManager (TDD)

**Files:**
- Modify: `crates/virelai_scene/src/scene_manager.rs`
- Create: `crates/virelai_scene/tests/scene_manager_test.rs`

- [ ] **Step 1: Write failing tests**

```rust
// crates/virelai_scene/tests/scene_manager_test.rs
use virelai_scene::scene_manager::SceneManager;
use virelai_scene::room::RoomDef;

const ROOM_A: &str = r#"(
    id: "room_a",
    background_color: (0.5, 0.0, 0.0, 1.0),
    layers: [],
    walk_areas: [(id: "main", polygon: [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)])],
    walkbehinds: [],
    hotspots: [],
    exits: [(id: "to_b", target_room: "room_b", region: (90.0, 0.0, 10.0, 100.0), transition: "fade")],
    music: None,
)"#;

const ROOM_B: &str = r#"(
    id: "room_b",
    background_color: (0.0, 0.0, 0.5, 1.0),
    layers: [],
    walk_areas: [(id: "main", polygon: [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)])],
    walkbehinds: [],
    hotspots: [],
    exits: [(id: "to_a", target_room: "room_a", region: (0.0, 0.0, 10.0, 100.0), transition: "fade")],
    music: None,
)"#;

#[test]
fn load_room_from_ron_string() {
    let mut mgr = SceneManager::new();
    mgr.load_room_from_ron(ROOM_A).unwrap();
    assert!(mgr.has_room("room_a"));
}

#[test]
fn set_current_room() {
    let mut mgr = SceneManager::new();
    mgr.load_room_from_ron(ROOM_A).unwrap();
    assert!(mgr.set_current_room("room_a"));
    assert_eq!(mgr.current_room_id(), Some("room_a"));
}

#[test]
fn current_room_returns_def() {
    let mut mgr = SceneManager::new();
    mgr.load_room_from_ron(ROOM_A).unwrap();
    mgr.set_current_room("room_a");
    let room = mgr.current_room().unwrap();
    assert_eq!(room.id, "room_a");
    assert_eq!(room.exits.len(), 1);
}

#[test]
fn switch_rooms() {
    let mut mgr = SceneManager::new();
    mgr.load_room_from_ron(ROOM_A).unwrap();
    mgr.load_room_from_ron(ROOM_B).unwrap();
    mgr.set_current_room("room_a");
    assert_eq!(mgr.current_room_id(), Some("room_a"));
    mgr.set_current_room("room_b");
    assert_eq!(mgr.current_room_id(), Some("room_b"));
}

#[test]
fn set_nonexistent_room_returns_false() {
    let mut mgr = SceneManager::new();
    assert!(!mgr.set_current_room("missing"));
    assert_eq!(mgr.current_room_id(), None);
}

#[test]
fn room_count() {
    let mut mgr = SceneManager::new();
    assert_eq!(mgr.room_count(), 0);
    mgr.load_room_from_ron(ROOM_A).unwrap();
    assert_eq!(mgr.room_count(), 1);
    mgr.load_room_from_ron(ROOM_B).unwrap();
    assert_eq!(mgr.room_count(), 2);
}

#[test]
fn get_room_by_id() {
    let mut mgr = SceneManager::new();
    mgr.load_room_from_ron(ROOM_A).unwrap();
    let room = mgr.room("room_a").unwrap();
    assert_eq!(room.walk_areas.len(), 1);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_scene --test scene_manager_test`
Expected: FAIL

- [ ] **Step 3: Implement SceneManager**

```rust
// crates/virelai_scene/src/scene_manager.rs
use std::collections::HashMap;
use crate::room::RoomDef;

/// Manages loaded rooms and the current room state.
pub struct SceneManager {
    rooms: HashMap<String, RoomDef>,
    current_room_id: Option<String>,
}

impl SceneManager {
    pub fn new() -> Self {
        Self {
            rooms: HashMap::new(),
            current_room_id: None,
        }
    }

    /// Load a room from a RON string. The room's `id` field is used as the key.
    pub fn load_room_from_ron(&mut self, ron_str: &str) -> Result<String, String> {
        let room = RoomDef::from_ron(ron_str)?;
        let id = room.id.clone();
        self.rooms.insert(id.clone(), room);
        Ok(id)
    }

    /// Load a room from a RON file.
    pub fn load_room_from_file(&mut self, path: &std::path::Path) -> Result<String, String> {
        let room = RoomDef::from_file(path)?;
        let id = room.id.clone();
        self.rooms.insert(id.clone(), room);
        Ok(id)
    }

    pub fn has_room(&self, id: &str) -> bool {
        self.rooms.contains_key(id)
    }

    pub fn room_count(&self) -> usize {
        self.rooms.len()
    }

    pub fn room(&self, id: &str) -> Option<&RoomDef> {
        self.rooms.get(id)
    }

    /// Set the current room. Returns false if the room doesn't exist.
    pub fn set_current_room(&mut self, id: &str) -> bool {
        if self.rooms.contains_key(id) {
            self.current_room_id = Some(id.to_string());
            true
        } else {
            false
        }
    }

    pub fn current_room_id(&self) -> Option<&str> {
        self.current_room_id.as_deref()
    }

    pub fn current_room(&self) -> Option<&RoomDef> {
        self.current_room_id.as_ref().and_then(|id| self.rooms.get(id))
    }
}

impl Default for SceneManager {
    fn default() -> Self {
        Self::new()
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_scene --test scene_manager_test -v`
Expected: all 7 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_scene/src/scene_manager.rs crates/virelai_scene/tests/scene_manager_test.rs
git commit -m "feat(scene): add SceneManager for loading rooms and tracking current room"
```

---

### Task 8: Audio Engine (Compile-Check)

**Files:**
- Modify: `crates/virelai_audio/src/engine.rs`

- [ ] **Step 1: Implement AudioEngine**

This wraps kira 0.12 for background music playback.

```rust
// crates/virelai_audio/src/engine.rs
use virelai_core::{VirelaiError, VirelaiResult};
use kira::AudioManager;
use kira::AudioManagerSettings;
use kira::DefaultBackend;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::tween::Tween;
use std::path::Path;

/// Wraps the kira audio manager for music playback.
pub struct AudioEngine {
    manager: Option<AudioManager<DefaultBackend>>,
    current_music: Option<StaticSoundHandle>,
}

impl AudioEngine {
    /// Initialize the audio engine. Returns Ok even if no audio device is available (becomes a no-op).
    pub fn new() -> VirelaiResult<Self> {
        let manager = match AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
            Ok(m) => {
                log::info!("Audio engine initialized");
                Some(m)
            }
            Err(e) => {
                log::warn!("Failed to initialize audio: {e} — audio will be disabled");
                None
            }
        };
        Ok(Self {
            manager,
            current_music: None,
        })
    }

    /// Play a music file. Stops any currently playing music.
    pub fn play_music(&mut self, path: &Path) -> VirelaiResult<()> {
        let manager = match &mut self.manager {
            Some(m) => m,
            None => return Ok(()), // no-op if audio disabled
        };

        // Stop current music
        self.stop_music();

        let sound_data = StaticSoundData::from_file(path)
            .map_err(|e| VirelaiError::Audio(format!("Failed to load audio {}: {e}", path.display())))?;

        let handle = manager.play(sound_data)
            .map_err(|e| VirelaiError::Audio(format!("Failed to play audio: {e}")))?;

        self.current_music = Some(handle);
        log::info!("Playing music: {}", path.display());
        Ok(())
    }

    /// Stop the current music.
    pub fn stop_music(&mut self) {
        if let Some(mut handle) = self.current_music.take() {
            handle.stop(Tween::default());
        }
    }

    /// Whether music is currently playing.
    pub fn is_playing(&self) -> bool {
        self.current_music.is_some()
    }

    /// Whether the audio engine is available.
    pub fn is_available(&self) -> bool {
        self.manager.is_some()
    }
}
```

NOTE: If kira 0.12 won't compile on this system (e.g., missing audio backend), create a stub implementation that logs and returns Ok for everything.

- [ ] **Step 2: Verify it compiles**

Run: `cargo check -p virelai_audio`

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_audio/src/engine.rs
git commit -m "feat(audio): add AudioEngine with kira-backed music playback"
```

---

### Task 9: Integration — Scene-Driven Game Loop

**Files:**
- Modify: `src/main.rs`
- Modify: `crates/virelai_render/src/renderer.rs` (add `clear_textures` method)
- Create: `test_rooms/tavern.ron`
- Create: `test_rooms/street.ron`

- [ ] **Step 1: Add clear_textures to Renderer**

Add this method to `crates/virelai_render/src/renderer.rs`:

```rust
/// Remove all loaded textures and their bind groups. Used during room transitions.
pub fn clear_textures(&mut self) {
    self.textures.clear();
    self.texture_bind_groups.clear();
}
```

- [ ] **Step 2: Create test room RON files**

```ron
// test_rooms/tavern.ron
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
            actions: {"look": "A dusty old barrel.", "interact": "It won't budge."},
        ),
        (
            id: "painting",
            name: "Painting",
            region: (500.0, 200.0, 120.0, 140.0),
            walk_to: Some((560.0, 410.0)),
            actions: {"look": "A painting of a ship at sea."},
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

```ron
// test_rooms/street.ron
(
    id: "street",
    background_color: (0.08, 0.12, 0.25, 1.0),
    layers: [],
    walk_areas: [
        (
            id: "road",
            polygon: [(40.0, 480.0), (1240.0, 480.0), (1240.0, 700.0), (40.0, 700.0)],
        ),
    ],
    walkbehinds: [],
    hotspots: [
        (
            id: "sign",
            name: "Wooden Sign",
            region: (600.0, 340.0, 100.0, 120.0),
            walk_to: Some((650.0, 490.0)),
            actions: {"look": "It reads: Welcome to Port Virelai"},
        ),
    ],
    exits: [
        (
            id: "to_tavern",
            target_room: "tavern",
            region: (0.0, 400.0, 40.0, 300.0),
            transition: "fade",
        ),
    ],
    music: None,
)
```

- [ ] **Step 3: Rewrite main.rs**

The new game loop:
- Load rooms from `test_rooms/` RON files on startup
- Start in "tavern" room
- Build WalkGrid and HotspotMap from current room's data
- **Left click on walk area:** pathfind and walk there (PathFollower)
- **Mouse hover on hotspot:** display name in window title
- **Left click on hotspot:** walk to walk_to point, then log action text
- **Player enters exit region:** transition to target room (change background, rebuild grid/hotspots, reposition player)
- **Escape:** quit

The implementer should read the current `src/main.rs` and evolve it. Key changes:
- Replace WASD movement with click-to-walk (PathFollower)
- Add SceneManager, WalkGrid, HotspotMap, PathFollower to App struct
- Add room setup function that builds WalkGrid/HotspotMap/textures from RoomDef
- Convert screen-space mouse click to world-space using camera position: `world = screen + camera.position()`
- Player walk animation triggers when PathFollower is active, idle when finished
- Exit check: test if player center is inside any exit region each frame
- On room transition: clear textures, rebuild for new room, position player at opposite exit

IMPORTANT implementation details:
- `HotspotMap::new()` takes `Vec<Hotspot>`, but room data has `Vec<HotspotDef>`. Convert: `HotspotDef` → `Hotspot` by mapping the tuple `region` to `Rect::new(x,y,w,h)` and `walk_to` tuple to `Vector2`.
- The WalkGrid cell size of 8.0 pixels works well for adventure games.
- For screen-to-world conversion: `world_pos = screen_pos + camera.position()`.
- The window title can be set via `window.set_title(&format!("Virelai — {}", hotspot_name))` when hovering.
- Keep the procedural background texture approach — create a single solid-color texture matching `room.background_color` to fill the screen.
- Keep the sprite sheet and animation system from Phase 2.

- [ ] **Step 4: Verify it compiles**

Run: `cargo check`

- [ ] **Step 5: Run and test manually**

Run: `cargo run`
Expected:
- Window opens showing tavern room (brown-ish background)
- Click on the walk area → player walks there via A* path
- Hover over "Old Barrel" or "Painting" → window title shows hotspot name
- Click on hotspot → player walks to walk_to point, action text logged
- Walk to right edge (exit region) → transition to street (blue-ish background)
- Walk to left edge of street → return to tavern
- Escape → quit

- [ ] **Step 6: Commit**

```bash
git add src/main.rs crates/virelai_render/src/renderer.rs test_rooms/
git commit -m "feat: integrate Phase 3 — click-to-walk, hotspots, room transitions, scene loading"
```

---

### Task 10: Final Verification

- [ ] **Step 1: Run all workspace tests**

Run: `cargo test --workspace`
Expected: all tests pass (Phase 1 + Phase 2 + Phase 3)

- [ ] **Step 2: Run clippy**

Run: `cargo clippy --workspace -- -D warnings`
Expected: 0 warnings

- [ ] **Step 3: Fix any issues and commit**

- [ ] **Step 4: Visual verification**

Run: `cargo run`
Verify: click-to-walk pathfinding, hotspot hover/click, room transitions all work.
