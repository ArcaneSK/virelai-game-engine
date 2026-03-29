// src/main.rs
use std::sync::Arc;
use std::time::Instant;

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

const WORLD_WIDTH: f32 = 2560.0;
const WORLD_HEIGHT: f32 = 720.0;
const PLAYER_SPEED: f32 = 200.0;
const SPRITE_SIZE: f32 = 64.0;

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

fn make_striped_texture(width: u32, height: u32, r: u8, g: u8, b: u8, stripe_w: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for _y in 0..height {
        for x in 0..width {
            let stripe = (x / stripe_w) % 2;
            let (cr, cg, cb) = if stripe == 0 {
                (r, g, b)
            } else {
                (
                    r.saturating_add(40),
                    g.saturating_add(40),
                    b.saturating_add(40),
                )
            };
            data.push(cr);
            data.push(cg);
            data.push(cb);
            data.push(255);
        }
    }
    data
}

/// 256×64 texture: 4 colored 64×64 squares representing walk-cycle frames.
fn make_sprite_sheet_texture() -> Vec<u8> {
    let width: u32 = 256;
    let height: u32 = 64;
    let frame_colors: [(u8, u8, u8); 4] = [
        (220, 80, 80),   // red-ish
        (80, 220, 80),   // green-ish
        (80, 80, 220),   // blue-ish
        (220, 200, 80),  // yellow-ish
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

    // Player state
    player_pos: Vector2,

    // Animation
    anim_state: AnimationStateMachine,
    sprite_sheet: SpriteSheet,

    // Texture indices (set after renderer init)
    bg_far_tex: usize,
    bg_mid_tex: usize,
    bg_main_tex: usize,
    sprite_tex: usize,
    walkbehind_tex: usize,

    // Walkbehind region
    walkbehind: WalkbehindRegion,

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

        // Sprite sheet: 256×64 texture, 4 cells of 64×64
        let sprite_sheet = SpriteSheet::from_grid(256, 64, 64, 64);

        // Idle animation: single frame (frame 0), loops
        let idle_anim = Animation::new(
            vec![AnimFrame { frame_index: 0, duration: 1.0 }],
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

        // Walkbehind region: a tree/pillar in the lower-center of the world.
        // baseline_y = 400 means sprites with foot_y >= 400 draw IN FRONT of it.
        let walkbehind = WalkbehindRegion::new(
            Rect::new(1100.0, 200.0, 200.0, 300.0),
            400.0,
        );

        // Player starts in the middle of the world.
        let player_pos = Vector2::new(WORLD_WIDTH / 2.0, WORLD_HEIGHT / 2.0);

        Self {
            config: WindowConfig::default(),
            window: None,
            renderer: None,
            camera: Camera2D::new(1280.0, 720.0), // default; resized on window creation
            input: InputState::new(),
            event_bus,
            should_quit: false,
            player_pos,
            anim_state,
            sprite_sheet,
            bg_far_tex: 0,
            bg_mid_tex: 0,
            bg_main_tex: 0,
            sprite_tex: 0,
            walkbehind_tex: 0,
            walkbehind,
            last_time: Instant::now(),
        }
    }

    /// Upload all procedural textures to the GPU.
    /// Must be called after the renderer is initialized.
    fn create_test_textures(&mut self) {
        let renderer = match &mut self.renderer {
            Some(r) => r,
            None => return,
        };

        // Far background: dark blue sky
        let far_data = make_solid_texture(256, 256, 20, 30, 80, 255);
        self.bg_far_tex = renderer
            .create_texture_rgba(&far_data, 256, 256)
            .expect("Failed to create far bg texture");

        // Mid background: purple hills, striped
        let mid_data = make_striped_texture(256, 256, 80, 40, 100, 32);
        self.bg_mid_tex = renderer
            .create_texture_rgba(&mid_data, 256, 256)
            .expect("Failed to create mid bg texture");

        // Main background: green ground, striped
        let main_data = make_striped_texture(256, 256, 30, 100, 40, 16);
        self.bg_main_tex = renderer
            .create_texture_rgba(&main_data, 256, 256)
            .expect("Failed to create main bg texture");

        // Sprite sheet: 4 colored squares
        let sheet_data = make_sprite_sheet_texture();
        self.sprite_tex = renderer
            .create_texture_rgba(&sheet_data, 256, 64)
            .expect("Failed to create sprite texture");

        // Walkbehind mask: semi-transparent brownish pillar
        let wb_data = make_solid_texture(200, 300, 120, 80, 40, 200);
        self.walkbehind_tex = renderer
            .create_texture_rgba(&wb_data, 200, 300)
            .expect("Failed to create walkbehind texture");

        log::info!("Test textures created");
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

        self.create_test_textures();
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
                // ── Timing ────────────────────────────────────────────────
                let now = Instant::now();
                let dt = now.duration_since(self.last_time).as_secs_f32().min(0.1);
                self.last_time = now;

                // ── Quit ──────────────────────────────────────────────────
                if self.input.is_key_pressed(KeyCode::Escape) {
                    self.event_bus.emit(EngineEvent::Shutdown);
                    self.should_quit = true;
                }

                // ── Movement ──────────────────────────────────────────────
                let mut vel = Vector2::ZERO;
                if self.input.is_key_down(KeyCode::ArrowLeft)
                    || self.input.is_key_down(KeyCode::KeyA)
                {
                    vel.x -= 1.0;
                }
                if self.input.is_key_down(KeyCode::ArrowRight)
                    || self.input.is_key_down(KeyCode::KeyD)
                {
                    vel.x += 1.0;
                }
                if self.input.is_key_down(KeyCode::ArrowUp)
                    || self.input.is_key_down(KeyCode::KeyW)
                {
                    vel.y -= 1.0;
                }
                if self.input.is_key_down(KeyCode::ArrowDown)
                    || self.input.is_key_down(KeyCode::KeyS)
                {
                    vel.y += 1.0;
                }

                let moving = vel.x != 0.0 || vel.y != 0.0;
                if moving {
                    vel = vel.normalized() * (PLAYER_SPEED * dt);
                    self.player_pos = self.player_pos + vel;
                    self.anim_state.set_state("walk");
                } else {
                    self.anim_state.set_state("idle");
                }

                // ── Clamp player to world bounds ──────────────────────────
                self.player_pos.x = self.player_pos.x.clamp(0.0, WORLD_WIDTH - SPRITE_SIZE);
                self.player_pos.y = self.player_pos.y.clamp(0.0, WORLD_HEIGHT - SPRITE_SIZE);

                // ── Animate ───────────────────────────────────────────────
                self.anim_state.update(dt);

                // ── Camera follow player center ───────────────────────────
                let player_center = Vector2::new(
                    self.player_pos.x + SPRITE_SIZE / 2.0,
                    self.player_pos.y + SPRITE_SIZE / 2.0,
                );
                self.camera.follow(player_center, dt);

                // ── Dispatch events ───────────────────────────────────────
                self.event_bus.dispatch();

                // ── Draw ──────────────────────────────────────────────────
                if let Some(renderer) = &mut self.renderer {
                    // --- Far background layer (scroll_factor 0.1, depth 0) ---
                    renderer.draw(DrawCommand {
                        texture_index: self.bg_far_tex,
                        src_rect: Rect::new(0.0, 0.0, 256.0, 256.0),
                        position: Vector2::new(0.0, 0.0),
                        size: Vector2::new(WORLD_WIDTH, WORLD_HEIGHT),
                        depth: 0.0,
                        scroll_factor: 0.1,
                    });

                    // --- Mid background layer (scroll_factor 0.5, depth 1) ---
                    renderer.draw(DrawCommand {
                        texture_index: self.bg_mid_tex,
                        src_rect: Rect::new(0.0, 0.0, 256.0, 256.0),
                        position: Vector2::new(0.0, 0.0),
                        size: Vector2::new(WORLD_WIDTH, WORLD_HEIGHT),
                        depth: 1.0,
                        scroll_factor: 0.5,
                    });

                    // --- Main background layer (scroll_factor 1.0, depth 2) ---
                    renderer.draw(DrawCommand {
                        texture_index: self.bg_main_tex,
                        src_rect: Rect::new(0.0, 0.0, 256.0, 256.0),
                        position: Vector2::new(0.0, 0.0),
                        size: Vector2::new(WORLD_WIDTH, WORLD_HEIGHT),
                        depth: 2.0,
                        scroll_factor: 1.0,
                    });

                    // --- Walkbehind mask (depth = walkbehind.depth()) ---
                    let wb_bounds = self.walkbehind.bounds;
                    renderer.draw(DrawCommand {
                        texture_index: self.walkbehind_tex,
                        src_rect: Rect::new(0.0, 0.0, wb_bounds.width, wb_bounds.height),
                        position: Vector2::new(wb_bounds.x, wb_bounds.y),
                        size: Vector2::new(wb_bounds.width, wb_bounds.height),
                        depth: self.walkbehind.depth(),
                        scroll_factor: 1.0,
                    });

                    // --- Player sprite (depth = foot Y) ---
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

                    // --- Render ---
                    if let Err(e) = renderer.render(&self.camera) {
                        log::error!("Render error: {e}");
                    }
                }

                // ── End frame ─────────────────────────────────────────────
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
