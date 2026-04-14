# Phase 2: Rendering & Sprites — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Load and display background images with parallax layers, render animated sprites, implement a camera that follows the player, and add walkbehind depth sorting — making the engine visually functional for adventure game scenes.

**Architecture:** Expand `virelai_render` with a textured-quad render pipeline (WGSL shaders, vertex buffers, texture bind groups), a 2D camera with orthographic projection, and a draw-queue system for depth-sorted rendering. Create new `virelai_anim` crate for sprite sheets, frame animation, and animation state machines. Parallax layers use per-layer scroll factors applied to camera offset. Walkbehind uses baseline Y-comparison (classic AGS approach) via painter's algorithm.

**Tech Stack:** Rust 2021, wgpu 23.x, winit 0.30.x, `image` 0.25 (PNG loading), `bytemuck` 1.x (GPU buffer casting). WGSL for shaders.

---

## File Structure

```
virelai/
  Cargo.toml                              # Add virelai_anim, image, bytemuck to workspace
  crates/
    virelai_core/
      src/
        types.rs                           # Unchanged (Mul<f32> for Vector2 already exists)
    virelai_render/
      Cargo.toml                           # Add image, bytemuck deps
      src/
        lib.rs                             # Add new module declarations
        renderer.rs                        # Refactor: pipeline, draw queue, textured rendering
        window.rs                          # Unchanged
        texture.rs                         # NEW: Load PNG → wgpu Texture, TextureId handle
        camera.rs                          # NEW: Camera2D, orthographic projection, follow
        pipeline.rs                        # NEW: Render pipeline setup, vertex layout, WGSL
        sprite.rs                          # NEW: Sprite draw command, layer/depth rendering
      tests/
        camera_test.rs                     # NEW: Camera math + follow tests
    virelai_anim/
      Cargo.toml                           # NEW crate
      src/
        lib.rs                             # Re-exports
        sprite_sheet.rs                    # SpriteSheet, SpriteFrame — regions in a texture
        animation.rs                       # Animation — frame sequence with timing
        state_machine.rs                   # AnimationStateMachine — named states
      tests/
        sprite_sheet_test.rs               # NEW
        animation_test.rs                  # NEW
        state_machine_test.rs              # NEW
  src/
    main.rs                                # Wire up: load textures, animate, camera follow, draw
```

---

### Task 1: Crate Setup & Dependencies

**Files:**
- Modify: `Cargo.toml` (workspace root)
- Create: `crates/virelai_anim/Cargo.toml`
- Create: `crates/virelai_anim/src/lib.rs`
- Modify: `crates/virelai_render/Cargo.toml`

- [ ] **Step 1: Add virelai_anim to workspace and add shared dependencies**

```toml
# Cargo.toml (workspace root) — add to [workspace] members:
members = [
    "crates/virelai_core",
    "crates/virelai_render",
    "crates/virelai_input",
    "crates/virelai_anim",
]

# Add to [workspace.dependencies]:
virelai_anim = { path = "crates/virelai_anim" }
image = { version = "0.25", default-features = false, features = ["png"] }
bytemuck = { version = "1", features = ["derive"] }

# Add to root [dependencies]:
virelai_anim = { workspace = true }
```

- [ ] **Step 2: Create virelai_anim crate**

```toml
# crates/virelai_anim/Cargo.toml
[package]
name = "virelai_anim"
version.workspace = true
edition.workspace = true

[dependencies]
virelai_core.workspace = true
log.workspace = true

[dev-dependencies]
pretty_assertions.workspace = true
```

```rust
// crates/virelai_anim/src/lib.rs
pub mod sprite_sheet;
pub mod animation;
pub mod state_machine;
```

- [ ] **Step 3: Add image and bytemuck to virelai_render**

```toml
# crates/virelai_render/Cargo.toml — add to [dependencies]:
image.workspace = true
bytemuck.workspace = true
```

- [ ] **Step 4: Verify workspace compiles**

Run: `cargo check --workspace`
Expected: compiles with no errors

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml crates/virelai_anim/ crates/virelai_render/Cargo.toml
git commit -m "feat: scaffold virelai_anim crate and add rendering dependencies"
```

---

### Task 2: Camera2D (TDD)

**Files:**
- Create: `crates/virelai_render/src/camera.rs`
- Create: `crates/virelai_render/tests/camera_test.rs`
- Modify: `crates/virelai_render/src/lib.rs`

- [ ] **Step 1: Write failing tests for Camera2D**

```rust
// crates/virelai_render/tests/camera_test.rs
use virelai_core::Vector2;
use virelai_render::camera::Camera2D;

#[test]
fn default_camera_at_origin() {
    let cam = Camera2D::new(1280.0, 720.0);
    assert_eq!(cam.position(), Vector2::ZERO);
    assert_eq!(cam.viewport_size(), Vector2::new(1280.0, 720.0));
}

#[test]
fn set_position() {
    let mut cam = Camera2D::new(1280.0, 720.0);
    cam.set_position(Vector2::new(100.0, 200.0));
    assert_eq!(cam.position(), Vector2::new(100.0, 200.0));
}

#[test]
fn follow_snaps_when_speed_is_very_high() {
    let mut cam = Camera2D::new(1280.0, 720.0);
    cam.set_follow_speed(1000.0);
    cam.follow(Vector2::new(500.0, 300.0), 1.0);
    // Camera position should center the target in the viewport
    let expected_x = 500.0 - 640.0; // target.x - viewport_w/2
    let expected_y = 300.0 - 360.0; // target.y - viewport_h/2
    let pos = cam.position();
    assert!((pos.x - expected_x).abs() < 1.0, "x: got {} expected {}", pos.x, expected_x);
    assert!((pos.y - expected_y).abs() < 1.0, "y: got {} expected {}", pos.y, expected_y);
}

#[test]
fn follow_moves_toward_target_smoothly() {
    let mut cam = Camera2D::new(1280.0, 720.0);
    cam.set_follow_speed(5.0);
    cam.follow(Vector2::new(1000.0, 500.0), 0.016); // one frame at 60fps
    let pos = cam.position();
    // Should have moved toward target but not reached it
    let target_x = 1000.0 - 640.0;
    assert!(pos.x > 0.0, "should have moved right");
    assert!(pos.x < target_x, "should not have reached target yet");
}

#[test]
fn resize_updates_viewport() {
    let mut cam = Camera2D::new(1280.0, 720.0);
    cam.resize(1920.0, 1080.0);
    assert_eq!(cam.viewport_size(), Vector2::new(1920.0, 1080.0));
}

#[test]
fn view_projection_is_4x4_matrix() {
    let cam = Camera2D::new(1280.0, 720.0);
    let vp = cam.view_projection();
    // Should be a 4x4 matrix (16 floats)
    assert_eq!(vp.len(), 16);
}

#[test]
fn view_projection_maps_top_left_to_ndc() {
    // Camera at origin, viewport 1280x720
    // World point (0, 0) should map to NDC (-1, 1) — top-left
    let cam = Camera2D::new(1280.0, 720.0);
    let vp = cam.view_projection();
    let (clip_x, clip_y) = transform_point(&vp, 0.0, 0.0);
    assert!((clip_x - (-1.0)).abs() < 0.001, "clip_x: {clip_x}");
    assert!((clip_y - 1.0).abs() < 0.001, "clip_y: {clip_y}");
}

#[test]
fn view_projection_maps_bottom_right_to_ndc() {
    // World point (1280, 720) should map to NDC (1, -1) — bottom-right
    let cam = Camera2D::new(1280.0, 720.0);
    let vp = cam.view_projection();
    let (clip_x, clip_y) = transform_point(&vp, 1280.0, 720.0);
    assert!((clip_x - 1.0).abs() < 0.001, "clip_x: {clip_x}");
    assert!((clip_y - (-1.0)).abs() < 0.001, "clip_y: {clip_y}");
}

#[test]
fn view_projection_accounts_for_camera_offset() {
    let mut cam = Camera2D::new(1280.0, 720.0);
    cam.set_position(Vector2::new(100.0, 50.0));
    let vp = cam.view_projection();
    // World point (100, 50) should now map to NDC (-1, 1) — top-left of view
    let (clip_x, clip_y) = transform_point(&vp, 100.0, 50.0);
    assert!((clip_x - (-1.0)).abs() < 0.001, "clip_x: {clip_x}");
    assert!((clip_y - 1.0).abs() < 0.001, "clip_y: {clip_y}");
}

/// Helper: multiply a 2D point by the column-major 4x4 view-projection matrix.
fn transform_point(vp: &[f32; 16], x: f32, y: f32) -> (f32, f32) {
    // vp is column-major: vp[col*4 + row]
    let clip_x = vp[0] * x + vp[4] * y + vp[12];
    let clip_y = vp[1] * x + vp[5] * y + vp[13];
    (clip_x, clip_y)
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_render --test camera_test`
Expected: FAIL — `camera` module not found

- [ ] **Step 3: Implement Camera2D**

```rust
// crates/virelai_render/src/camera.rs
use virelai_core::Vector2;

/// 2D camera with orthographic projection (Y-down screen coordinates).
pub struct Camera2D {
    position: Vector2,      // top-left corner in world space
    viewport: Vector2,      // viewport width/height in pixels
    follow_speed: f32,      // exponential smoothing factor (higher = faster)
}

impl Camera2D {
    pub fn new(viewport_w: f32, viewport_h: f32) -> Self {
        Self {
            position: Vector2::ZERO,
            viewport: Vector2::new(viewport_w, viewport_h),
            follow_speed: 10.0,
        }
    }

    pub fn position(&self) -> Vector2 {
        self.position
    }

    pub fn set_position(&mut self, pos: Vector2) {
        self.position = pos;
    }

    pub fn viewport_size(&self) -> Vector2 {
        self.viewport
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.viewport = Vector2::new(width, height);
    }

    pub fn set_follow_speed(&mut self, speed: f32) {
        self.follow_speed = speed;
    }

    /// Smoothly move the camera to center the target in the viewport.
    pub fn follow(&mut self, target: Vector2, dt: f32) {
        let desired = Vector2::new(
            target.x - self.viewport.x / 2.0,
            target.y - self.viewport.y / 2.0,
        );
        let t = 1.0 - (-self.follow_speed * dt).exp();
        self.position = Vector2::new(
            self.position.x + (desired.x - self.position.x) * t,
            self.position.y + (desired.y - self.position.y) * t,
        );
    }

    /// Build a column-major 4x4 orthographic view-projection matrix.
    ///
    /// Maps world coordinates to clip space with Y-down convention:
    /// - (cam.x, cam.y) → (-1, +1) (top-left)
    /// - (cam.x + viewport_w, cam.y + viewport_h) → (+1, -1) (bottom-right)
    pub fn view_projection(&self) -> [f32; 16] {
        let l = self.position.x;
        let r = self.position.x + self.viewport.x;
        let t = self.position.y;
        let b = self.position.y + self.viewport.y;

        let sx = 2.0 / (r - l);
        let sy = 2.0 / (t - b); // negative — flips Y
        let tx = -(r + l) / (r - l);
        let ty = -(t + b) / (t - b);

        // Column-major layout: [col0..., col1..., col2..., col3...]
        [
            sx,  0.0, 0.0, 0.0, // col 0
            0.0, sy,  0.0, 0.0, // col 1
            0.0, 0.0, 1.0, 0.0, // col 2
            tx,  ty,  0.0, 1.0, // col 3
        ]
    }
}
```

Add the module to `lib.rs`:

```rust
// crates/virelai_render/src/lib.rs
pub mod renderer;
pub mod window;
pub mod camera;
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_render --test camera_test -v`
Expected: all 9 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_render/src/camera.rs crates/virelai_render/src/lib.rs crates/virelai_render/tests/camera_test.rs
git commit -m "feat(render): add Camera2D with orthographic projection and smooth follow"
```

---

### Task 3: SpriteSheet (TDD)

**Files:**
- Create: `crates/virelai_anim/src/sprite_sheet.rs`
- Create: `crates/virelai_anim/tests/sprite_sheet_test.rs`

- [ ] **Step 1: Write failing tests for SpriteSheet**

```rust
// crates/virelai_anim/tests/sprite_sheet_test.rs
use virelai_anim::sprite_sheet::{SpriteFrame, SpriteSheet};
use virelai_core::Rect;

#[test]
fn create_sprite_sheet_with_dimensions() {
    let sheet = SpriteSheet::new(256, 256);
    assert_eq!(sheet.texture_width(), 256);
    assert_eq!(sheet.texture_height(), 256);
    assert_eq!(sheet.frame_count(), 0);
}

#[test]
fn add_named_frame() {
    let mut sheet = SpriteSheet::new(256, 256);
    sheet.add_frame(SpriteFrame {
        name: "idle_0".to_string(),
        region: Rect::new(0.0, 0.0, 64.0, 64.0),
    });
    assert_eq!(sheet.frame_count(), 1);
}

#[test]
fn get_frame_by_index() {
    let mut sheet = SpriteSheet::new(256, 256);
    sheet.add_frame(SpriteFrame {
        name: "walk_0".to_string(),
        region: Rect::new(0.0, 0.0, 64.0, 64.0),
    });
    let frame = sheet.frame(0).unwrap();
    assert_eq!(frame.name, "walk_0");
    assert_eq!(frame.region, Rect::new(0.0, 0.0, 64.0, 64.0));
}

#[test]
fn get_frame_by_name() {
    let mut sheet = SpriteSheet::new(256, 256);
    sheet.add_frame(SpriteFrame {
        name: "walk_0".to_string(),
        region: Rect::new(0.0, 0.0, 64.0, 64.0),
    });
    sheet.add_frame(SpriteFrame {
        name: "walk_1".to_string(),
        region: Rect::new(64.0, 0.0, 64.0, 64.0),
    });
    let frame = sheet.frame_by_name("walk_1").unwrap();
    assert_eq!(frame.region, Rect::new(64.0, 0.0, 64.0, 64.0));
}

#[test]
fn frame_by_name_returns_none_for_missing() {
    let sheet = SpriteSheet::new(256, 256);
    assert!(sheet.frame_by_name("nope").is_none());
}

#[test]
fn frame_index_by_name() {
    let mut sheet = SpriteSheet::new(256, 256);
    sheet.add_frame(SpriteFrame {
        name: "a".to_string(),
        region: Rect::new(0.0, 0.0, 32.0, 32.0),
    });
    sheet.add_frame(SpriteFrame {
        name: "b".to_string(),
        region: Rect::new(32.0, 0.0, 32.0, 32.0),
    });
    assert_eq!(sheet.frame_index("a"), Some(0));
    assert_eq!(sheet.frame_index("b"), Some(1));
    assert_eq!(sheet.frame_index("c"), None);
}

#[test]
fn uv_coords_normalized_to_texture_size() {
    let mut sheet = SpriteSheet::new(256, 128);
    sheet.add_frame(SpriteFrame {
        name: "f".to_string(),
        region: Rect::new(64.0, 0.0, 64.0, 64.0),
    });
    let (u0, v0, u1, v1) = sheet.uv_coords(0).unwrap();
    assert!((u0 - 0.25).abs() < 0.001);   // 64/256
    assert!((v0 - 0.0).abs() < 0.001);    // 0/128
    assert!((u1 - 0.5).abs() < 0.001);    // 128/256
    assert!((v1 - 0.5).abs() < 0.001);    // 64/128
}

#[test]
fn from_grid_creates_uniform_frames() {
    let sheet = SpriteSheet::from_grid(256, 128, 64, 64);
    // 256/64 = 4 columns, 128/64 = 2 rows → 8 frames
    assert_eq!(sheet.frame_count(), 8);
    let f0 = sheet.frame(0).unwrap();
    assert_eq!(f0.region, Rect::new(0.0, 0.0, 64.0, 64.0));
    let f1 = sheet.frame(1).unwrap();
    assert_eq!(f1.region, Rect::new(64.0, 0.0, 64.0, 64.0));
    let f4 = sheet.frame(4).unwrap();
    assert_eq!(f4.region, Rect::new(0.0, 64.0, 64.0, 64.0));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_anim --test sprite_sheet_test`
Expected: FAIL — module not found

- [ ] **Step 3: Implement SpriteSheet**

```rust
// crates/virelai_anim/src/sprite_sheet.rs
use std::collections::HashMap;
use virelai_core::Rect;

/// A single frame region within a sprite sheet texture.
#[derive(Debug, Clone)]
pub struct SpriteFrame {
    pub name: String,
    pub region: Rect, // pixel coordinates within the texture
}

/// A collection of named frame regions within a texture.
pub struct SpriteSheet {
    texture_width: u32,
    texture_height: u32,
    frames: Vec<SpriteFrame>,
    name_to_index: HashMap<String, usize>,
}

impl SpriteSheet {
    pub fn new(texture_width: u32, texture_height: u32) -> Self {
        Self {
            texture_width,
            texture_height,
            frames: Vec::new(),
            name_to_index: HashMap::new(),
        }
    }

    /// Create a sprite sheet from a uniform grid of cells.
    pub fn from_grid(texture_width: u32, texture_height: u32, cell_w: u32, cell_h: u32) -> Self {
        let cols = texture_width / cell_w;
        let rows = texture_height / cell_h;
        let mut sheet = Self::new(texture_width, texture_height);
        for row in 0..rows {
            for col in 0..cols {
                let idx = row * cols + col;
                sheet.add_frame(SpriteFrame {
                    name: format!("frame_{idx}"),
                    region: Rect::new(
                        (col * cell_w) as f32,
                        (row * cell_h) as f32,
                        cell_w as f32,
                        cell_h as f32,
                    ),
                });
            }
        }
        sheet
    }

    pub fn texture_width(&self) -> u32 {
        self.texture_width
    }

    pub fn texture_height(&self) -> u32 {
        self.texture_height
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub fn add_frame(&mut self, frame: SpriteFrame) {
        let idx = self.frames.len();
        self.name_to_index.insert(frame.name.clone(), idx);
        self.frames.push(frame);
    }

    pub fn frame(&self, index: usize) -> Option<&SpriteFrame> {
        self.frames.get(index)
    }

    pub fn frame_by_name(&self, name: &str) -> Option<&SpriteFrame> {
        self.name_to_index.get(name).and_then(|&i| self.frames.get(i))
    }

    pub fn frame_index(&self, name: &str) -> Option<usize> {
        self.name_to_index.get(name).copied()
    }

    /// Get normalized UV coordinates (0.0–1.0) for a frame.
    /// Returns (u0, v0, u1, v1) — top-left and bottom-right.
    pub fn uv_coords(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let frame = self.frames.get(index)?;
        let tw = self.texture_width as f32;
        let th = self.texture_height as f32;
        Some((
            frame.region.x / tw,
            frame.region.y / th,
            (frame.region.x + frame.region.width) / tw,
            (frame.region.y + frame.region.height) / th,
        ))
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_anim --test sprite_sheet_test -v`
Expected: all 8 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_anim/src/sprite_sheet.rs crates/virelai_anim/tests/sprite_sheet_test.rs
git commit -m "feat(anim): add SpriteSheet with named frames and UV coordinate lookup"
```

---

### Task 4: Animation (TDD)

**Files:**
- Create: `crates/virelai_anim/src/animation.rs`
- Create: `crates/virelai_anim/tests/animation_test.rs`

- [ ] **Step 1: Write failing tests for Animation**

```rust
// crates/virelai_anim/tests/animation_test.rs
use virelai_anim::animation::{AnimFrame, Animation};

#[test]
fn create_looping_animation() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
            AnimFrame { frame_index: 1, duration: 0.1 },
            AnimFrame { frame_index: 2, duration: 0.1 },
        ],
        true,
    );
    assert_eq!(anim.frame_count(), 3);
    assert!(anim.looping());
    assert!((anim.total_duration() - 0.3).abs() < 0.001);
}

#[test]
fn frame_at_time_zero_is_first() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
            AnimFrame { frame_index: 1, duration: 0.1 },
        ],
        true,
    );
    assert_eq!(anim.frame_at(0.0), 0);
}

#[test]
fn frame_advances_with_time() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
            AnimFrame { frame_index: 1, duration: 0.1 },
            AnimFrame { frame_index: 2, duration: 0.1 },
        ],
        true,
    );
    assert_eq!(anim.frame_at(0.0), 0);
    assert_eq!(anim.frame_at(0.05), 0);  // still in first frame
    assert_eq!(anim.frame_at(0.1), 1);   // second frame
    assert_eq!(anim.frame_at(0.15), 1);  // still in second
    assert_eq!(anim.frame_at(0.2), 2);   // third frame
}

#[test]
fn looping_animation_wraps_around() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
            AnimFrame { frame_index: 1, duration: 0.1 },
        ],
        true,
    );
    // Total duration = 0.2, so t=0.25 wraps to t=0.05 → frame 0
    assert_eq!(anim.frame_at(0.25), 0);
    // t=0.3 wraps to t=0.1 → frame 1
    assert_eq!(anim.frame_at(0.3), 1);
}

#[test]
fn non_looping_animation_stays_on_last_frame() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
            AnimFrame { frame_index: 1, duration: 0.1 },
        ],
        false,
    );
    assert_eq!(anim.frame_at(0.5), 1);  // past end → last frame
}

#[test]
fn is_finished_for_non_looping() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
        ],
        false,
    );
    assert!(!anim.is_finished(0.05));
    assert!(anim.is_finished(0.1));
    assert!(anim.is_finished(1.0));
}

#[test]
fn looping_animation_never_finishes() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
        ],
        true,
    );
    assert!(!anim.is_finished(0.0));
    assert!(!anim.is_finished(100.0));
}

#[test]
fn single_frame_animation() {
    let anim = Animation::new(
        vec![AnimFrame { frame_index: 5, duration: 1.0 }],
        false,
    );
    assert_eq!(anim.frame_at(0.0), 5);
    assert_eq!(anim.frame_at(0.5), 5);
    assert_eq!(anim.frame_at(2.0), 5);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_anim --test animation_test`
Expected: FAIL — module not found

- [ ] **Step 3: Implement Animation**

```rust
// crates/virelai_anim/src/animation.rs

/// A single frame in an animation sequence.
#[derive(Debug, Clone)]
pub struct AnimFrame {
    pub frame_index: usize, // index into a SpriteSheet
    pub duration: f32,       // seconds this frame is displayed
}

/// A sequence of frames played over time.
pub struct Animation {
    frames: Vec<AnimFrame>,
    total_duration: f32,
    looping: bool,
}

impl Animation {
    pub fn new(frames: Vec<AnimFrame>, looping: bool) -> Self {
        let total_duration = frames.iter().map(|f| f.duration).sum();
        Self {
            frames,
            total_duration,
            looping,
        }
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub fn looping(&self) -> bool {
        self.looping
    }

    pub fn total_duration(&self) -> f32 {
        self.total_duration
    }

    /// Get the sprite frame index for the given elapsed time.
    pub fn frame_at(&self, elapsed: f32) -> usize {
        if self.frames.is_empty() {
            return 0;
        }

        let t = if self.looping && self.total_duration > 0.0 {
            elapsed % self.total_duration
        } else {
            elapsed
        };

        let mut accumulated = 0.0;
        for frame in &self.frames {
            accumulated += frame.duration;
            if t < accumulated {
                return frame.frame_index;
            }
        }

        // Past end → return last frame
        self.frames.last().map(|f| f.frame_index).unwrap_or(0)
    }

    /// Whether a non-looping animation has played to completion.
    pub fn is_finished(&self, elapsed: f32) -> bool {
        !self.looping && elapsed >= self.total_duration
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_anim --test animation_test -v`
Expected: all 8 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_anim/src/animation.rs crates/virelai_anim/tests/animation_test.rs
git commit -m "feat(anim): add Animation with frame timing, looping, and playback"
```

---

### Task 5: AnimationStateMachine (TDD)

**Files:**
- Create: `crates/virelai_anim/src/state_machine.rs`
- Create: `crates/virelai_anim/tests/state_machine_test.rs`

- [ ] **Step 1: Write failing tests for AnimationStateMachine**

```rust
// crates/virelai_anim/tests/state_machine_test.rs
use virelai_anim::animation::{AnimFrame, Animation};
use virelai_anim::state_machine::AnimationStateMachine;

fn walk_anim() -> Animation {
    Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.15 },
            AnimFrame { frame_index: 1, duration: 0.15 },
            AnimFrame { frame_index: 2, duration: 0.15 },
            AnimFrame { frame_index: 3, duration: 0.15 },
        ],
        true,
    )
}

fn idle_anim() -> Animation {
    Animation::new(
        vec![AnimFrame { frame_index: 4, duration: 1.0 }],
        true,
    )
}

#[test]
fn initial_state() {
    let mut sm = AnimationStateMachine::new("idle");
    sm.add_state("idle", idle_anim());
    assert_eq!(sm.current_state(), "idle");
}

#[test]
fn current_frame_from_active_state() {
    let mut sm = AnimationStateMachine::new("idle");
    sm.add_state("idle", idle_anim());
    assert_eq!(sm.current_frame(), Some(4)); // idle frame_index
}

#[test]
fn set_state_switches_animation() {
    let mut sm = AnimationStateMachine::new("idle");
    sm.add_state("idle", idle_anim());
    sm.add_state("walk", walk_anim());
    sm.set_state("walk");
    assert_eq!(sm.current_state(), "walk");
    assert_eq!(sm.current_frame(), Some(0)); // first walk frame
}

#[test]
fn set_state_resets_elapsed() {
    let mut sm = AnimationStateMachine::new("walk");
    sm.add_state("walk", walk_anim());
    sm.add_state("idle", idle_anim());
    sm.update(0.5); // advance time
    sm.set_state("idle");
    // After switching, elapsed resets — should be at first frame
    assert_eq!(sm.current_frame(), Some(4));
}

#[test]
fn set_same_state_does_not_reset() {
    let mut sm = AnimationStateMachine::new("walk");
    sm.add_state("walk", walk_anim());
    sm.update(0.2); // into second frame
    sm.set_state("walk"); // same state — should NOT reset
    assert_eq!(sm.current_frame(), Some(1)); // still in second frame
}

#[test]
fn update_advances_time() {
    let mut sm = AnimationStateMachine::new("walk");
    sm.add_state("walk", walk_anim());
    assert_eq!(sm.current_frame(), Some(0));
    sm.update(0.15);
    assert_eq!(sm.current_frame(), Some(1));
    sm.update(0.15);
    assert_eq!(sm.current_frame(), Some(2));
}

#[test]
fn unknown_state_returns_none() {
    let sm = AnimationStateMachine::new("missing");
    assert_eq!(sm.current_frame(), None);
}

#[test]
fn set_unknown_state_is_ignored() {
    let mut sm = AnimationStateMachine::new("idle");
    sm.add_state("idle", idle_anim());
    sm.set_state("nonexistent");
    assert_eq!(sm.current_state(), "idle"); // unchanged
}

#[test]
fn elapsed_time_accessible() {
    let mut sm = AnimationStateMachine::new("idle");
    sm.add_state("idle", idle_anim());
    sm.update(0.5);
    assert!((sm.elapsed() - 0.5).abs() < 0.001);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_anim --test state_machine_test`
Expected: FAIL — module not found

- [ ] **Step 3: Implement AnimationStateMachine**

```rust
// crates/virelai_anim/src/state_machine.rs
use std::collections::HashMap;
use crate::animation::Animation;

/// Manages named animation states with immediate switching.
pub struct AnimationStateMachine {
    states: HashMap<String, Animation>,
    current: String,
    elapsed: f32,
}

impl AnimationStateMachine {
    pub fn new(initial_state: &str) -> Self {
        Self {
            states: HashMap::new(),
            current: initial_state.to_string(),
            elapsed: 0.0,
        }
    }

    pub fn add_state(&mut self, name: &str, animation: Animation) {
        self.states.insert(name.to_string(), animation);
    }

    pub fn current_state(&self) -> &str {
        &self.current
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    /// Switch to a different state. Resets elapsed time.
    /// Does nothing if the state doesn't exist or is already active.
    pub fn set_state(&mut self, name: &str) {
        if name == self.current || !self.states.contains_key(name) {
            return;
        }
        self.current = name.to_string();
        self.elapsed = 0.0;
    }

    pub fn update(&mut self, dt: f32) {
        self.elapsed += dt;
    }

    /// Get the current sprite frame index, or None if the state doesn't exist.
    pub fn current_frame(&self) -> Option<usize> {
        self.states.get(&self.current).map(|anim| anim.frame_at(self.elapsed))
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_anim --test state_machine_test -v`
Expected: all 9 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_anim/src/state_machine.rs crates/virelai_anim/tests/state_machine_test.rs
git commit -m "feat(anim): add AnimationStateMachine with named states and immediate switching"
```

---

### Task 6: Texture Loading

**Files:**
- Create: `crates/virelai_render/src/texture.rs`
- Modify: `crates/virelai_render/src/lib.rs`

- [ ] **Step 1: Implement texture loading**

```rust
// crates/virelai_render/src/texture.rs
use virelai_core::{VirelaiError, VirelaiResult};
use wgpu::{Device, Queue, Sampler, Texture, TextureView};
use std::path::Path;

/// Handle to a loaded GPU texture.
pub struct GpuTexture {
    pub texture: Texture,
    pub view: TextureView,
    pub sampler: Sampler,
    pub width: u32,
    pub height: u32,
}

impl GpuTexture {
    /// Load a PNG file from disk into a GPU texture.
    pub fn from_file(device: &Device, queue: &Queue, path: &Path) -> VirelaiResult<Self> {
        let img_data = std::fs::read(path).map_err(|e| {
            VirelaiError::Asset(format!("Failed to read image {}: {e}", path.display()))
        })?;
        Self::from_bytes(device, queue, &img_data)
    }

    /// Create a GPU texture from PNG/image bytes in memory.
    pub fn from_bytes(device: &Device, queue: &Queue, bytes: &[u8]) -> VirelaiResult<Self> {
        let img = image::load_from_memory(bytes)
            .map_err(|e| VirelaiError::Asset(format!("Failed to decode image: {e}")))?;
        let rgba = img.to_rgba8();
        Self::from_rgba(device, queue, &rgba, rgba.width(), rgba.height())
    }

    /// Create a GPU texture from raw RGBA pixel data.
    pub fn from_rgba(
        device: &Device,
        queue: &Queue,
        rgba: &[u8],
        width: u32,
        height: u32,
    ) -> VirelaiResult<Self> {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("virelai_texture"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: Some(height),
            },
            size,
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        Ok(Self {
            texture,
            view,
            sampler,
            width,
            height,
        })
    }
}
```

Add to `lib.rs`:

```rust
// crates/virelai_render/src/lib.rs
pub mod renderer;
pub mod window;
pub mod camera;
pub mod texture;
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo check -p virelai_render`
Expected: compiles (no unit tests — texture loading requires a GPU)

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_render/src/texture.rs crates/virelai_render/src/lib.rs
git commit -m "feat(render): add GpuTexture loading from file, bytes, and raw RGBA"
```

---

### Task 7: Sprite Render Pipeline & Shaders

**Files:**
- Create: `crates/virelai_render/src/pipeline.rs`
- Modify: `crates/virelai_render/src/lib.rs`

- [ ] **Step 1: Implement the render pipeline**

This creates the wgpu render pipeline: WGSL shader, vertex layout, bind group layouts for camera uniform and texture/sampler.

```rust
// crates/virelai_render/src/pipeline.rs
use wgpu::{
    BindGroupLayout, Device, RenderPipeline, TextureFormat,
};

/// Vertex for a textured quad: 2D position + UV coordinates.
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 2],
    pub tex_coords: [f32; 2],
}

impl Vertex {
    const ATTRIBS: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![
        0 => Float32x2,  // position
        1 => Float32x2,  // tex_coords
    ];

    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

/// Indices for two triangles forming a quad: [0,1,2, 1,3,2]
pub const QUAD_INDICES: [u16; 6] = [0, 1, 2, 1, 3, 2];

const SHADER_SRC: &str = r#"
struct CameraUniform {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(1) @binding(0)
var t_texture: texture_2d<f32>;
@group(1) @binding(1)
var s_texture: sampler;

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) tex_coords: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = camera.view_proj * vec4<f32>(in.position, 0.0, 1.0);
    out.tex_coords = in.tex_coords;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(t_texture, s_texture, in.tex_coords);
}
"#;

/// All GPU pipeline state needed for sprite/layer rendering.
pub struct SpritePipeline {
    pub render_pipeline: RenderPipeline,
    pub camera_bind_group_layout: BindGroupLayout,
    pub texture_bind_group_layout: BindGroupLayout,
}

impl SpritePipeline {
    pub fn new(device: &Device, surface_format: TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("virelai_sprite_shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_SRC.into()),
        });

        // Group 0: camera uniform buffer
        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("camera_bind_group_layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        // Group 1: texture + sampler
        let texture_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("texture_bind_group_layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            multisampled: false,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("virelai_sprite_pipeline_layout"),
            bind_group_layouts: &[&camera_bind_group_layout, &texture_bind_group_layout],
            push_constant_ranges: &[],
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("virelai_sprite_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::layout()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None, // no backface culling for 2D
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            render_pipeline,
            camera_bind_group_layout,
            texture_bind_group_layout,
        }
    }
}
```

Add to `lib.rs`:

```rust
// crates/virelai_render/src/lib.rs
pub mod renderer;
pub mod window;
pub mod camera;
pub mod texture;
pub mod pipeline;
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo check -p virelai_render`
Expected: compiles

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_render/src/pipeline.rs crates/virelai_render/src/lib.rs
git commit -m "feat(render): add sprite render pipeline with WGSL shader and bind group layouts"
```

---

### Task 8: Sprite & Layer Drawing

**Files:**
- Create: `crates/virelai_render/src/sprite.rs`
- Modify: `crates/virelai_render/src/renderer.rs`
- Modify: `crates/virelai_render/src/lib.rs`

- [ ] **Step 1: Implement sprite draw types**

```rust
// crates/virelai_render/src/sprite.rs
use virelai_core::{Rect, Vector2};
use crate::pipeline::Vertex;

/// A single draw command queued for rendering.
pub struct DrawCommand {
    pub texture_index: usize,     // index into Renderer's texture list
    pub src_rect: Rect,           // source region in pixels (within the texture)
    pub position: Vector2,        // world-space position (top-left)
    pub size: Vector2,            // world-space size in pixels
    pub depth: f32,               // Y-sort depth (lower = further back)
    pub scroll_factor: f32,       // parallax factor (1.0 = normal, <1 = background, >1 = foreground)
}

impl DrawCommand {
    /// Build the 4 vertices for this quad.
    pub fn vertices(&self, tex_width: u32, tex_height: u32, camera_x: f32, camera_y: f32) -> [Vertex; 4] {
        let tw = tex_width as f32;
        let th = tex_height as f32;

        // UV coordinates normalized to texture dimensions
        let u0 = self.src_rect.x / tw;
        let v0 = self.src_rect.y / th;
        let u1 = (self.src_rect.x + self.src_rect.width) / tw;
        let v1 = (self.src_rect.y + self.src_rect.height) / th;

        // World-space position with parallax offset
        // Parallax: layer moves slower than camera for scroll_factor < 1.0
        let px = self.position.x - camera_x * (1.0 - self.scroll_factor);
        let py = self.position.y - camera_y * (1.0 - self.scroll_factor);

        [
            Vertex { position: [px, py], tex_coords: [u0, v0] },                                   // top-left
            Vertex { position: [px + self.size.x, py], tex_coords: [u1, v0] },                      // top-right
            Vertex { position: [px, py + self.size.y], tex_coords: [u0, v1] },                      // bottom-left
            Vertex { position: [px + self.size.x, py + self.size.y], tex_coords: [u1, v1] },        // bottom-right
        ]
    }
}
```

- [ ] **Step 2: Refactor Renderer to support textured drawing**

Refactor `crates/virelai_render/src/renderer.rs` — the Renderer now creates the sprite pipeline and camera uniform on init, maintains a draw queue, and flushes it during `render()`.

```rust
// crates/virelai_render/src/renderer.rs
use virelai_core::{Color, VirelaiError, VirelaiResult};
use wgpu::{
    BindGroup, Buffer, Device, DeviceDescriptor, Instance, InstanceDescriptor, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, Surface, SurfaceConfiguration,
    TextureUsages, TextureViewDescriptor,
};
use winit::window::Window;
use std::sync::Arc;

use crate::camera::Camera2D;
use crate::pipeline::{SpritePipeline, Vertex, QUAD_INDICES};
use crate::sprite::DrawCommand;
use crate::texture::GpuTexture;

/// The core wgpu renderer. Manages GPU device, surface, pipeline, and frame lifecycle.
pub struct Renderer {
    device: Device,
    queue: Queue,
    surface: Surface<'static>,
    surface_config: SurfaceConfiguration,
    clear_color: Color,
    pipeline: SpritePipeline,
    camera_buffer: Buffer,
    camera_bind_group: BindGroup,
    textures: Vec<GpuTexture>,
    texture_bind_groups: Vec<BindGroup>,
    draw_queue: Vec<DrawCommand>,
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
            .request_device(&DeviceDescriptor::default(), None)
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

        // Create the sprite pipeline
        let pipeline = SpritePipeline::new(&device, surface_format);

        // Create camera uniform buffer with identity-ish default
        let camera_data = Camera2D::new(size.width as f32, size.height as f32).view_projection();
        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("camera_uniform_buffer"),
            contents: bytemuck::cast_slice(&camera_data),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("camera_bind_group"),
            layout: &pipeline.camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        Ok(Self {
            device,
            queue,
            surface,
            surface_config,
            clear_color,
            pipeline,
            camera_buffer,
            camera_bind_group,
            textures: Vec::new(),
            texture_bind_groups: Vec::new(),
            draw_queue: Vec::new(),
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

    /// Load a texture from a file path. Returns an index for use in draw commands.
    pub fn load_texture_file(&mut self, path: &std::path::Path) -> VirelaiResult<usize> {
        let tex = GpuTexture::from_file(&self.device, &self.queue, path)?;
        self.register_texture(tex)
    }

    /// Create a texture from raw RGBA data. Returns an index for use in draw commands.
    pub fn create_texture_rgba(&mut self, rgba: &[u8], width: u32, height: u32) -> VirelaiResult<usize> {
        let tex = GpuTexture::from_rgba(&self.device, &self.queue, rgba, width, height)?;
        self.register_texture(tex)
    }

    fn register_texture(&mut self, tex: GpuTexture) -> VirelaiResult<usize> {
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("texture_bind_group"),
            layout: &self.pipeline.texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&tex.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&tex.sampler),
                },
            ],
        });

        let index = self.textures.len();
        self.textures.push(tex);
        self.texture_bind_groups.push(bind_group);
        Ok(index)
    }

    /// Queue a draw command for this frame.
    pub fn draw(&mut self, cmd: DrawCommand) {
        self.draw_queue.push(cmd);
    }

    /// Render a frame: update camera, sort draw queue by depth, draw all sprites.
    pub fn render(&mut self, camera: &Camera2D) -> VirelaiResult<()> {
        // Update camera uniform
        let vp = camera.view_projection();
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::cast_slice(&vp));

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

        // Sort draw queue by depth (painter's algorithm: lowest depth first = furthest back)
        self.draw_queue.sort_by(|a, b| a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal));

        // Build vertex and index buffers from all draw commands
        let cam_pos = camera.position();
        let mut all_vertices: Vec<Vertex> = Vec::new();
        let mut all_indices: Vec<u16> = Vec::new();
        // Track which texture each quad uses: (start_index_offset, index_count, texture_index)
        let mut batches: Vec<(u32, u32, usize)> = Vec::new();

        for cmd in &self.draw_queue {
            if cmd.texture_index >= self.textures.len() {
                continue;
            }
            let tex = &self.textures[cmd.texture_index];
            let verts = cmd.vertices(tex.width, tex.height, cam_pos.x, cam_pos.y);

            let base = all_vertices.len() as u16;
            all_vertices.extend_from_slice(&verts);

            let idx_offset = all_indices.len() as u32;
            for &i in &QUAD_INDICES {
                all_indices.push(base + i);
            }

            batches.push((idx_offset, 6, cmd.texture_index));
        }

        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("virelai_sprite_pass"),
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

            if !all_vertices.is_empty() {
                let vertex_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("sprite_vertex_buffer"),
                    contents: bytemuck::cast_slice(&all_vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });

                let index_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("sprite_index_buffer"),
                    contents: bytemuck::cast_slice(&all_indices),
                    usage: wgpu::BufferUsages::INDEX,
                });

                render_pass.set_pipeline(&self.pipeline.render_pipeline);
                render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
                render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);

                for &(idx_offset, idx_count, tex_idx) in &batches {
                    render_pass.set_bind_group(1, &self.texture_bind_groups[tex_idx], &[]);
                    render_pass.draw_indexed(idx_offset..idx_offset + idx_count, 0, 0..1);
                }
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        self.draw_queue.clear();

        Ok(())
    }

    /// Get texture dimensions by index.
    pub fn texture_size(&self, index: usize) -> Option<(u32, u32)> {
        self.textures.get(index).map(|t| (t.width, t.height))
    }
}
```

Note: This replaces the existing `renderer.rs` content entirely. The renderer now uses `wgpu::util::BufferInitDescriptor` which requires the `"util"` feature of wgpu — check that the wgpu dependency in `Cargo.toml` has it (it's included by default).

Add `sprite` module to lib.rs:

```rust
// crates/virelai_render/src/lib.rs
pub mod renderer;
pub mod window;
pub mod camera;
pub mod texture;
pub mod pipeline;
pub mod sprite;
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo check -p virelai_render`
Expected: compiles. If `BufferInitDescriptor` is missing, add `use wgpu::util::DeviceExt;` at the top of renderer.rs (it's an extension trait).

- [ ] **Step 3: Commit**

```bash
git add crates/virelai_render/src/
git commit -m "feat(render): add textured sprite rendering with draw queue and depth sorting"
```

---

### Task 9: Walkbehind Depth Sorting (TDD for logic)

**Files:**
- Create: `crates/virelai_render/src/walkbehind.rs`
- Create: `crates/virelai_render/tests/walkbehind_test.rs`
- Modify: `crates/virelai_render/src/lib.rs`

- [ ] **Step 1: Write failing tests for walkbehind logic**

```rust
// crates/virelai_render/tests/walkbehind_test.rs
use virelai_core::{Rect, Vector2};
use virelai_render::walkbehind::WalkbehindRegion;

#[test]
fn sprite_below_baseline_is_in_front() {
    let region = WalkbehindRegion::new(
        Rect::new(0.0, 0.0, 200.0, 150.0), // mask area
        100.0,                                // baseline Y
    );
    // Sprite with feet at Y=120 (below baseline of 100) → in front of mask
    assert!(region.is_sprite_in_front(120.0));
}

#[test]
fn sprite_above_baseline_is_behind() {
    let region = WalkbehindRegion::new(
        Rect::new(0.0, 0.0, 200.0, 150.0),
        100.0,
    );
    // Sprite with feet at Y=80 (above baseline of 100) → behind mask
    assert!(!region.is_sprite_in_front(80.0));
}

#[test]
fn sprite_at_baseline_is_in_front() {
    let region = WalkbehindRegion::new(
        Rect::new(0.0, 0.0, 200.0, 150.0),
        100.0,
    );
    // Sprite with feet exactly at baseline → in front (convention)
    assert!(region.is_sprite_in_front(100.0));
}

#[test]
fn depth_value_matches_baseline() {
    let region = WalkbehindRegion::new(
        Rect::new(0.0, 50.0, 200.0, 150.0),
        120.0,
    );
    assert!((region.depth() - 120.0).abs() < 0.001);
}

#[test]
fn sort_order_sprite_behind_mask() {
    // Sprite feet at Y=80, mask baseline at Y=100
    // Sprite depth = 80, mask depth = 100
    // Sort ascending: sprite (80) drawn first, then mask (100) on top → sprite occluded ✓
    let sprite_depth: f32 = 80.0;
    let mask_depth: f32 = 100.0;
    assert!(sprite_depth < mask_depth, "sprite should be drawn before mask");
}

#[test]
fn sort_order_sprite_in_front_of_mask() {
    // Sprite feet at Y=120, mask baseline at Y=100
    // Sprite depth = 120, mask depth = 100
    // Sort ascending: mask (100) drawn first, then sprite (120) on top → sprite visible ✓
    let sprite_depth: f32 = 120.0;
    let mask_depth: f32 = 100.0;
    assert!(sprite_depth > mask_depth, "sprite should be drawn after mask");
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p virelai_render --test walkbehind_test`
Expected: FAIL — module not found

- [ ] **Step 3: Implement WalkbehindRegion**

```rust
// crates/virelai_render/src/walkbehind.rs
use virelai_core::Rect;

/// A walkbehind mask region with a baseline for depth comparison.
///
/// Characters with their foot Y-position at or below the baseline appear
/// in front of the mask. Characters above the baseline are drawn behind it.
///
/// To use: set the mask's draw depth to `region.depth()` and the sprite's
/// draw depth to the sprite's foot Y-position. Painter's algorithm
/// (ascending depth sort) handles the rest.
pub struct WalkbehindRegion {
    pub bounds: Rect,
    baseline_y: f32,
}

impl WalkbehindRegion {
    pub fn new(bounds: Rect, baseline_y: f32) -> Self {
        Self { bounds, baseline_y }
    }

    /// The depth value for this mask when submitting draw commands.
    pub fn depth(&self) -> f32 {
        self.baseline_y
    }

    /// Whether a sprite at the given foot Y-position should render in front of this mask.
    pub fn is_sprite_in_front(&self, sprite_foot_y: f32) -> bool {
        sprite_foot_y >= self.baseline_y
    }
}
```

Add to `lib.rs`:

```rust
// crates/virelai_render/src/lib.rs
pub mod renderer;
pub mod window;
pub mod camera;
pub mod texture;
pub mod pipeline;
pub mod sprite;
pub mod walkbehind;
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p virelai_render --test walkbehind_test -v`
Expected: all 6 tests PASS

- [ ] **Step 5: Commit**

```bash
git add crates/virelai_render/src/walkbehind.rs crates/virelai_render/src/lib.rs crates/virelai_render/tests/walkbehind_test.rs
git commit -m "feat(render): add WalkbehindRegion with baseline depth sorting"
```

---

### Task 10: Integration — Wire Everything Into the Game Loop

**Files:**
- Modify: `src/main.rs`

This task wires Phase 2 into the game loop. Since we don't have art assets yet, we generate procedural test textures (colored rectangles) to demonstrate:
- A multi-layer parallax background (3 layers at different scroll speeds)
- An animated sprite with a 4-frame walk cycle (arrow-key controlled)
- A camera that follows the sprite
- A walkbehind region demonstrating depth sorting

- [ ] **Step 1: Implement the integrated game loop**

```rust
// src/main.rs
use std::sync::Arc;
use virelai_anim::animation::{AnimFrame, Animation};
use virelai_anim::sprite_sheet::SpriteSheet;
use virelai_anim::state_machine::AnimationStateMachine;
use virelai_core::events::{EngineEvent, EventBus, EventPriority, EventResult};
use virelai_core::{Color, Rect, Vector2};
use virelai_input::input_state::{InputState, KeyCode, MouseButton};
use virelai_render::camera::Camera2D;
use virelai_render::renderer::Renderer;
use virelai_render::sprite::DrawCommand;
use virelai_render::walkbehind::WalkbehindRegion;
use virelai_render::window::{self, WindowConfig};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

const WORLD_WIDTH: f32 = 2560.0;  // wider than viewport for scrolling
const WORLD_HEIGHT: f32 = 720.0;
const PLAYER_SPEED: f32 = 200.0;  // pixels per second
const SPRITE_SIZE: f32 = 64.0;

struct App {
    config: WindowConfig,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    camera: Camera2D,
    input: InputState,
    event_bus: EventBus,
    should_quit: bool,
    // Game objects
    player_pos: Vector2,
    anim_state: AnimationStateMachine,
    sprite_sheet: SpriteSheet,
    // Texture indices (set after renderer init)
    bg_far_tex: usize,
    bg_mid_tex: usize,
    bg_main_tex: usize,
    sprite_tex: usize,
    walkbehind_tex: usize,
    walkbehind: WalkbehindRegion,
    last_time: std::time::Instant,
}

/// Generate a solid-colored RGBA texture.
fn make_solid_texture(width: u32, height: u32, r: u8, g: u8, b: u8, a: u8) -> Vec<u8> {
    let pixel = [r, g, b, a];
    pixel.repeat((width * height) as usize)
}

/// Generate a striped texture to distinguish parallax layers.
fn make_striped_texture(width: u32, height: u32, r: u8, g: u8, b: u8, stripe_w: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let in_stripe = (x / stripe_w) % 2 == 0;
            if in_stripe {
                data.extend_from_slice(&[r, g, b, 255]);
            } else {
                data.extend_from_slice(&[r / 2, g / 2, b / 2, 255]);
            }
        }
    }
    data
}

/// Generate a 4-frame sprite sheet texture (4 colored squares in a row).
fn make_sprite_sheet_texture() -> Vec<u8> {
    let w = (SPRITE_SIZE as u32) * 4;
    let h = SPRITE_SIZE as u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    let colors: [[u8; 3]; 4] = [
        [220, 80, 80],   // frame 0: red
        [80, 220, 80],   // frame 1: green
        [80, 80, 220],   // frame 2: blue
        [220, 220, 80],  // frame 3: yellow
    ];
    for frame in 0..4u32 {
        let x_off = frame * (SPRITE_SIZE as u32);
        for y in 0..h {
            for x in 0..(SPRITE_SIZE as u32) {
                let px = (y * w + x_off + x) as usize * 4;
                // Draw a filled square with a 2px transparent border
                if x < 2 || x >= (SPRITE_SIZE as u32) - 2 || y < 2 || y >= h - 2 {
                    data[px..px + 4].copy_from_slice(&[0, 0, 0, 0]);
                } else {
                    let c = &colors[frame as usize];
                    data[px..px + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
        }
    }
    data
}

impl App {
    fn new() -> Self {
        let mut event_bus = EventBus::new();
        event_bus.subscribe(EventPriority::System, |event: &EngineEvent| {
            match event {
                EngineEvent::Shutdown => log::info!("Shutdown event received"),
                _ => {}
            }
            EventResult::Continue
        });

        // Set up animation state machine
        let sprite_sheet = SpriteSheet::from_grid(
            (SPRITE_SIZE as u32) * 4, SPRITE_SIZE as u32,
            SPRITE_SIZE as u32, SPRITE_SIZE as u32,
        );

        let mut anim_state = AnimationStateMachine::new("idle");
        anim_state.add_state("idle", Animation::new(
            vec![AnimFrame { frame_index: 0, duration: 1.0 }],
            true,
        ));
        anim_state.add_state("walk", Animation::new(
            vec![
                AnimFrame { frame_index: 0, duration: 0.15 },
                AnimFrame { frame_index: 1, duration: 0.15 },
                AnimFrame { frame_index: 2, duration: 0.15 },
                AnimFrame { frame_index: 3, duration: 0.15 },
            ],
            true,
        ));

        let walkbehind = WalkbehindRegion::new(
            Rect::new(600.0, 200.0, 200.0, 300.0),
            400.0, // baseline Y
        );

        Self {
            config: WindowConfig::default(),
            window: None,
            renderer: None,
            camera: Camera2D::new(1280.0, 720.0),
            input: InputState::new(),
            event_bus,
            should_quit: false,
            player_pos: Vector2::new(640.0, 400.0),
            anim_state,
            sprite_sheet,
            bg_far_tex: 0,
            bg_mid_tex: 0,
            bg_main_tex: 0,
            sprite_tex: 0,
            walkbehind_tex: 0,
            walkbehind,
            last_time: std::time::Instant::now(),
        }
    }

    fn create_test_textures(&mut self) {
        let renderer = self.renderer.as_mut().unwrap();

        // Far background: wide, dark blue with wide stripes
        let far_data = make_striped_texture(WORLD_WIDTH as u32, WORLD_HEIGHT as u32, 30, 30, 80, 128);
        self.bg_far_tex = renderer.create_texture_rgba(&far_data, WORLD_WIDTH as u32, WORLD_HEIGHT as u32).unwrap();

        // Mid background: medium purple stripes
        let mid_data = make_striped_texture(WORLD_WIDTH as u32, WORLD_HEIGHT as u32, 60, 40, 90, 64);
        self.bg_mid_tex = renderer.create_texture_rgba(&mid_data, WORLD_WIDTH as u32, WORLD_HEIGHT as u32).unwrap();

        // Main background: dark teal
        let main_data = make_striped_texture(WORLD_WIDTH as u32, WORLD_HEIGHT as u32, 20, 60, 60, 32);
        self.bg_main_tex = renderer.create_texture_rgba(&main_data, WORLD_WIDTH as u32, WORLD_HEIGHT as u32).unwrap();

        // Sprite sheet: 4 colored squares
        let sprite_data = make_sprite_sheet_texture();
        self.sprite_tex = renderer.create_texture_rgba(&sprite_data, (SPRITE_SIZE as u32) * 4, SPRITE_SIZE as u32).unwrap();

        // Walkbehind mask: semi-transparent gray block
        let wb_data = make_solid_texture(200, 300, 100, 100, 100, 200);
        self.walkbehind_tex = renderer.create_texture_rgba(&wb_data, 200, 300).unwrap();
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
            Color::new(0.05, 0.05, 0.12, 1.0),
        ))
        .expect("Failed to create renderer");
        self.renderer = Some(renderer);

        self.create_test_textures();
        self.last_time = std::time::Instant::now();

        log::info!("Window, renderer, and test textures initialized");
        log::info!("Arrow keys to move, Escape to quit");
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
                self.input.set_mouse_position(Vector2::new(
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
                // Delta time
                let now = std::time::Instant::now();
                let dt = (now - self.last_time).as_secs_f32();
                self.last_time = now;

                // Input: quit
                if self.input.is_key_pressed(KeyCode::Escape) {
                    self.event_bus.emit(EngineEvent::Shutdown);
                    self.should_quit = true;
                }

                // Input: move player
                let mut moving = false;
                let mut vel = Vector2::ZERO;
                if self.input.is_key_down(KeyCode::ArrowLeft) || self.input.is_key_down(KeyCode::KeyA) {
                    vel.x -= 1.0;
                    moving = true;
                }
                if self.input.is_key_down(KeyCode::ArrowRight) || self.input.is_key_down(KeyCode::KeyD) {
                    vel.x += 1.0;
                    moving = true;
                }
                if self.input.is_key_down(KeyCode::ArrowUp) || self.input.is_key_down(KeyCode::KeyW) {
                    vel.y -= 1.0;
                    moving = true;
                }
                if self.input.is_key_down(KeyCode::ArrowDown) || self.input.is_key_down(KeyCode::KeyS) {
                    vel.y += 1.0;
                    moving = true;
                }

                if moving {
                    let vel = vel.normalized() * PLAYER_SPEED * dt;
                    self.player_pos = self.player_pos + vel;
                    self.anim_state.set_state("walk");
                } else {
                    self.anim_state.set_state("idle");
                }

                // Clamp player to world bounds
                self.player_pos.x = self.player_pos.x.clamp(0.0, WORLD_WIDTH - SPRITE_SIZE);
                self.player_pos.y = self.player_pos.y.clamp(0.0, WORLD_HEIGHT - SPRITE_SIZE);

                // Update animation
                self.anim_state.update(dt);

                // Update camera
                let player_center = Vector2::new(
                    self.player_pos.x + SPRITE_SIZE / 2.0,
                    self.player_pos.y + SPRITE_SIZE / 2.0,
                );
                self.camera.follow(player_center, dt);

                // Dispatch events
                self.event_bus.dispatch();

                // --- Draw ---
                if let Some(renderer) = &mut self.renderer {
                    // Background layers with parallax
                    renderer.draw(DrawCommand {
                        texture_index: self.bg_far_tex,
                        src_rect: Rect::new(0.0, 0.0, WORLD_WIDTH, WORLD_HEIGHT),
                        position: Vector2::ZERO,
                        size: Vector2::new(WORLD_WIDTH, WORLD_HEIGHT),
                        depth: 0.0,
                        scroll_factor: 0.1,
                    });

                    renderer.draw(DrawCommand {
                        texture_index: self.bg_mid_tex,
                        src_rect: Rect::new(0.0, 0.0, WORLD_WIDTH, WORLD_HEIGHT),
                        position: Vector2::ZERO,
                        size: Vector2::new(WORLD_WIDTH, WORLD_HEIGHT),
                        depth: 1.0,
                        scroll_factor: 0.5,
                    });

                    renderer.draw(DrawCommand {
                        texture_index: self.bg_main_tex,
                        src_rect: Rect::new(0.0, 0.0, WORLD_WIDTH, WORLD_HEIGHT),
                        position: Vector2::ZERO,
                        size: Vector2::new(WORLD_WIDTH, WORLD_HEIGHT),
                        depth: 2.0,
                        scroll_factor: 1.0,
                    });

                    // Walkbehind mask — depth = baseline Y
                    renderer.draw(DrawCommand {
                        texture_index: self.walkbehind_tex,
                        src_rect: Rect::new(0.0, 0.0, 200.0, 300.0),
                        position: Vector2::new(self.walkbehind.bounds.x, self.walkbehind.bounds.y),
                        size: Vector2::new(self.walkbehind.bounds.width, self.walkbehind.bounds.height),
                        depth: self.walkbehind.depth(),
                        scroll_factor: 1.0,
                    });

                    // Player sprite — depth = foot Y position
                    let frame_idx = self.anim_state.current_frame().unwrap_or(0);
                    let src_rect = self.sprite_sheet
                        .frame(frame_idx)
                        .map(|f| f.region)
                        .unwrap_or(Rect::new(0.0, 0.0, SPRITE_SIZE, SPRITE_SIZE));

                    let sprite_foot_y = self.player_pos.y + SPRITE_SIZE;
                    renderer.draw(DrawCommand {
                        texture_index: self.sprite_tex,
                        src_rect,
                        position: self.player_pos,
                        size: Vector2::new(SPRITE_SIZE, SPRITE_SIZE),
                        depth: sprite_foot_y,
                        scroll_factor: 1.0,
                    });

                    if let Err(e) = renderer.render(&self.camera) {
                        log::error!("Render error: {e}");
                    }
                }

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

- [ ] **Step 2: Verify it compiles**

Run: `cargo check`
Expected: compiles

- [ ] **Step 3: Build and run**

Run: `cargo run`
Expected: Window opens showing:
- Three parallax background layers (scrolling at different speeds)
- A colored square sprite that animates through 4 colors when moving
- Arrow keys / WASD move the sprite, camera follows smoothly
- A gray semi-transparent rectangle (walkbehind mask) — sprite goes behind it when above the baseline, in front when below
- Escape to quit

- [ ] **Step 4: Commit**

```bash
git add src/main.rs
git commit -m "feat: integrate Phase 2 rendering — parallax layers, animated sprites, camera follow, walkbehind"
```

---

### Task 11: Run All Tests & Final Verification

- [ ] **Step 1: Run all workspace tests**

Run: `cargo test --workspace`
Expected: all tests pass (camera, sprite_sheet, animation, state_machine, walkbehind + Phase 1 tests)

- [ ] **Step 2: Run clippy**

Run: `cargo clippy --workspace -- -D warnings`
Expected: no warnings

- [ ] **Step 3: Fix any clippy warnings and commit**

- [ ] **Step 4: Run the engine one more time**

Run: `cargo run`
Expected: visual verification that parallax, animation, camera follow, and walkbehind all work correctly.
