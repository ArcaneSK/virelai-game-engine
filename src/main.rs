// src/main.rs
use std::sync::Arc;
use std::time::Instant;

use virelai_anim::animation::{AnimFrame, Animation};
use virelai_anim::sprite_sheet::SpriteSheet;
use virelai_anim::state_machine::AnimationStateMachine;
use virelai_audio::engine::AudioEngine;
use virelai_core::events::{EngineEvent, EventBus, EventPriority, EventResult};
use virelai_core::{Color, Rect, Vector2};
use virelai_input::input_state::{InputState, KeyCode, MouseButton};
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

// ── Texture helpers ──────────────────────────────────────────────────────────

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

/// 256x64 texture: 4 colored 64x64 squares representing walk-cycle frames.
fn make_sprite_sheet_texture() -> Vec<u8> {
    let width: u32 = 256;
    let height: u32 = 64;
    let frame_colors: [(u8, u8, u8); 4] = [
        (220, 80, 80),  // red-ish
        (80, 220, 80),  // green-ish
        (80, 80, 220),  // blue-ish
        (220, 200, 80), // yellow-ish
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

// ── App ──────────────────────────────────────────────────────────────────────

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
    #[allow(dead_code)] // Will be used when rooms have music
    audio_engine: Option<AudioEngine>,

    // Room runtime data
    walk_grid: Option<WalkGrid>,
    hotspot_map: Option<HotspotMap>,
    path_follower: Option<PathFollower>,

    // Player state
    player_pos: Vector2,

    // Animation
    anim_state: AnimationStateMachine,
    sprite_sheet: SpriteSheet,

    // Texture indices (set after renderer init)
    bg_tex: usize,
    sprite_tex: usize,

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

        // Audio engine (may fail gracefully)
        let audio_engine = match AudioEngine::new() {
            Ok(ae) => Some(ae),
            Err(e) => {
                log::warn!("Audio init failed: {e}");
                None
            }
        };

        // Sprite sheet: 256x64 texture, 4 cells of 64x64
        let sprite_sheet = SpriteSheet::from_grid(256, 64, 64, 64);

        // Idle animation: single frame (frame 0), loops
        let idle_anim = Animation::new(
            vec![AnimFrame {
                frame_index: 0,
                duration: 1.0,
            }],
            true,
        );

        // Walk animation: 4 frames at 0.15 s each, loops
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

        // Player starts in the middle of the tavern floor walk area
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
            walk_grid: None,
            hotspot_map: None,
            path_follower: None,
            player_pos,
            anim_state,
            sprite_sheet,
            bg_tex: 0,
            sprite_tex: 0,
            last_time: Instant::now(),
        }
    }

    /// Set up runtime data for the current room: WalkGrid, HotspotMap, bg texture.
    fn setup_room(&mut self) {
        let room = match self.scene_manager.current_room() {
            Some(r) => r,
            None => return,
        };

        // Build WalkGrid from the first walk area polygon
        if let Some(wa) = room.walk_areas.first() {
            let polygon = Polygon::from_tuples(&wa.polygon);
            self.walk_grid = Some(WalkGrid::from_polygon(&polygon, WALK_GRID_CELL_SIZE));
            log::info!("WalkGrid built from walk area '{}'", wa.id);
        } else {
            self.walk_grid = None;
        }

        // Build HotspotMap from room hotspot definitions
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
        log::info!("HotspotMap built with {} hotspots", hotspots.len());
        self.hotspot_map = Some(HotspotMap::new(hotspots));

        // Clear any active path
        self.path_follower = None;

        // Create background texture from room's background_color
        let (cr, cg, cb, ca) = room.background_color;
        let bg_data = make_solid_texture(
            64,
            64,
            (cr * 255.0) as u8,
            (cg * 255.0) as u8,
            (cb * 255.0) as u8,
            (ca * 255.0) as u8,
        );

        if let Some(renderer) = &mut self.renderer {
            // Set clear color
            renderer.set_clear_color(Color::new(cr, cg, cb, ca));

            // Create bg texture
            self.bg_tex = renderer
                .create_texture_rgba(&bg_data, 64, 64)
                .expect("Failed to create bg texture");
        }

        log::info!(
            "Room '{}' set up (bg color: ({:.2},{:.2},{:.2},{:.2}))",
            room.id,
            cr,
            cg,
            cb,
            ca,
        );
    }

    /// Transition to a different room. Clears textures, rebuilds everything.
    fn transition_to_room(&mut self, target_room_id: &str, exit_id: &str) {
        log::info!(
            "Transitioning to room '{}' via exit '{}'",
            target_room_id,
            exit_id
        );

        // Clear GPU textures
        if let Some(renderer) = &mut self.renderer {
            renderer.clear_textures();
        }

        // Switch room in scene manager
        if !self.scene_manager.set_current_room(target_room_id) {
            log::error!("Target room '{}' not found!", target_room_id);
            return;
        }

        // Re-create sprite texture (was cleared)
        let sheet_data = make_sprite_sheet_texture();
        if let Some(renderer) = &mut self.renderer {
            self.sprite_tex = renderer
                .create_texture_rgba(&sheet_data, 256, 64)
                .expect("Failed to re-create sprite texture");
        }

        // Set up the new room (builds walk grid, hotspot map, bg texture)
        self.setup_room();

        // Reposition player near the opposite exit in the new room
        if let Some(room) = self.scene_manager.current_room() {
            // Find an exit in the new room that leads back to where we came from
            // and place the player near it
            let mut placed = false;
            for exit in &room.exits {
                // The opposite exit leads back to the room we just left
                // Position player just inside the walk area near that exit
                if exit.id != exit_id {
                    let (ex, ey, ew, eh) = exit.region;
                    // Place player center near the exit but offset inward
                    let px = if ex < 100.0 {
                        ex + ew + 40.0
                    } else {
                        ex - 40.0 - SPRITE_SIZE
                    };
                    let py = ey + eh / 2.0 - SPRITE_SIZE / 2.0;
                    self.player_pos = Vector2::new(px, py);
                    placed = true;
                    break;
                }
            }
            if !placed {
                // Fallback: center of first walk area
                if let Some(wa) = room.walk_areas.first() {
                    let bb = Polygon::from_tuples(&wa.polygon).bounding_box();
                    self.player_pos = Vector2::new(
                        bb.x + bb.width / 2.0 - SPRITE_SIZE / 2.0,
                        bb.y + bb.height / 2.0 - SPRITE_SIZE / 2.0,
                    );
                }
            }
        }

        log::info!(
            "Player placed at ({:.0}, {:.0})",
            self.player_pos.x,
            self.player_pos.y
        );
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let win =
            window::create_window(event_loop, &self.config).expect("Failed to create window");
        let win = Arc::new(win);

        // Sync camera viewport to actual window size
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
                    self.event_bus.emit(EngineEvent::Shutdown);
                    self.should_quit = true;
                }

                // ── Mouse hover: show hotspot name in window title ───────
                let screen_mouse = self.input.mouse_position();
                let cam_pos = self.camera.position();
                let world_mouse = Vector2::new(
                    screen_mouse.x + cam_pos.x,
                    screen_mouse.y + cam_pos.y,
                );

                if let Some(hmap) = &self.hotspot_map {
                    if let Some(hs) = hmap.hotspot_at(world_mouse) {
                        if let Some(win) = &self.window {
                            win.set_title(&hs.name);
                        }
                    } else if let Some(win) = &self.window {
                        win.set_title(&self.config.title);
                    }
                }

                // ── Left click: walk to point or interact with hotspot ───
                if self.input.is_mouse_pressed(MouseButton::Left) {
                    // Check if clicking a hotspot
                    let clicked_hotspot = self
                        .hotspot_map
                        .as_ref()
                        .and_then(|hmap| hmap.hotspot_at(world_mouse))
                        .map(|hs| (hs.walk_to, hs.id.clone(), hs.actions.clone()));

                    if let Some((walk_to, hotspot_id, actions)) = clicked_hotspot {
                        // Walk to the hotspot's walk_to point, then log action
                        let target = walk_to.unwrap_or(world_mouse);
                        let player_center = Vector2::new(
                            self.player_pos.x + SPRITE_SIZE / 2.0,
                            self.player_pos.y + SPRITE_SIZE / 2.0,
                        );
                        if let Some(grid) = &self.walk_grid {
                            if let Some(path) = grid.find_path(player_center, target) {
                                self.path_follower =
                                    Some(PathFollower::new(path, PLAYER_SPEED));
                            }
                        }
                        // Log the action text
                        if let Some(text) = actions.get("look") {
                            log::info!("[{}] {}", hotspot_id, text);
                        }
                        if let Some(text) = actions.get("interact") {
                            log::info!("[{}] {}", hotspot_id, text);
                        }
                    } else {
                        // Walk to clicked point in walk area
                        let player_center = Vector2::new(
                            self.player_pos.x + SPRITE_SIZE / 2.0,
                            self.player_pos.y + SPRITE_SIZE / 2.0,
                        );
                        if let Some(grid) = &self.walk_grid {
                            if let Some(path) = grid.find_path(player_center, world_mouse) {
                                self.path_follower =
                                    Some(PathFollower::new(path, PLAYER_SPEED));
                            }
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
                    } else {
                        moving = true;
                    }
                }

                // ── Animation state ──────────────────────────────────────
                if moving {
                    self.anim_state.set_state("walk");
                } else {
                    self.anim_state.set_state("idle");
                }
                self.anim_state.update(dt);

                // ── Check exits ──────────────────────────────────────────
                let player_center = Vector2::new(
                    self.player_pos.x + SPRITE_SIZE / 2.0,
                    self.player_pos.y + SPRITE_SIZE / 2.0,
                );

                // Gather exit info before mutating self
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

                // ── Camera follow player center ──────────────────────────
                let player_center = Vector2::new(
                    self.player_pos.x + SPRITE_SIZE / 2.0,
                    self.player_pos.y + SPRITE_SIZE / 2.0,
                );
                self.camera.follow(player_center, dt);

                // ── Dispatch events ──────────────────────────────────────
                self.event_bus.dispatch();

                // ── Draw ─────────────────────────────────────────────────
                if let Some(renderer) = &mut self.renderer {
                    // Background (full screen, scroll 1.0, depth 0)
                    renderer.draw(DrawCommand {
                        texture_index: self.bg_tex,
                        src_rect: Rect::new(0.0, 0.0, 64.0, 64.0),
                        position: Vector2::new(0.0, 0.0),
                        size: Vector2::new(1280.0, 720.0),
                        depth: 0.0,
                        scroll_factor: 1.0,
                    });

                    // Player sprite (depth = foot Y)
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
