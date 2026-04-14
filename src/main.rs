// src/main.rs
use std::sync::Arc;
use std::time::Instant;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "virelai", about = "Virelai Adventure Game Engine")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the game (default)
    Run {
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
        /// Enable release mode (compressed saves)
        #[arg(long)]
        release: bool,
    },
    /// Launch the scene editor
    Editor {
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
    },
    /// Validate project files
    Check {
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
        /// Locale to validate (e.g. "en", "fr")
        #[arg(long)]
        locale: Option<String>,
    },
    /// Build a distributable game package
    Build {
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
        /// Target platform (e.g. "windows")
        #[arg(long)]
        target: String,
        /// Build in release mode
        #[arg(long)]
        release: bool,
    },
    /// Pack assets into a .vpak archive
    Pack {
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
    },
    /// Create a new game project
    New {
        /// Project name
        name: String,
        /// Project template (reserved for future use)
        #[arg(long)]
        template: Option<String>,
    },
    /// Voice and TTS management
    Voice {
        /// Action: setup, list, test
        action: String,
        /// Path to project.toml
        #[arg(long)]
        project: Option<String>,
    },
}

use std::sync::mpsc;

use virelai_ai::{AIContext, DialogTurn, HttpBackend, generate_response};
use virelai_asset::catalog::{AssetCatalog, AssetType, ScanDirs};
use virelai_asset::watcher::FileWatcher;
use virelai_project::config::MenuTheme;
use virelai_project::context::{discover_project_toml, ProjectContext};
use virelai_project::settings::{PlayerSettings, ResolvedSettings};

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

use virelai_asset::vpak::VpakReader;
use virelai_plugin::registry::PluginRegistry;
use virelai_project::string_table::StringTable;
use virelai_voice::backend::TTSBackend;
use virelai_voice::voice_profile::{AudioFormat, TTSRequest, TTSResult, TTSError};
use virelai_voice::viseme::VisemeData;

use virelai_debug::overlay::{
    DebugOverlay, DebugColorTextures,
    draw_hotspot_overlay, draw_walkgrid_overlay, draw_walkarea_overlay,
    draw_exit_overlay, draw_player_info, draw_perf_stats,
};
use virelai_debug::console::{DebugConsole, draw_console};
use virelai_debug::commands::{ConsoleAction, ConsoleContext, COMMAND_NAMES, execute_command};
use virelai_debug::perf::PerfStats;
use virelai_script::actions::{ScriptAction, ScriptDrawCommand};
use virelai_script::api::EngineContextSnapshot;
use virelai_script::loader::discover_scripts;
use virelai_script::runtime::{ScriptRuntime, event_to_data};
use virelai_script::pyo3_runtime::PyO3Runtime;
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

// -- Options menu constants --------------------------------------------------

const MENU_PANEL_X: f32 = 190.0;
const MENU_PANEL_Y: f32 = 60.0;
const MENU_PANEL_W: f32 = 900.0;
const MENU_PANEL_H: f32 = 600.0;
const MENU_TAB_Y: f32 = 70.0;
const MENU_TAB_HEIGHT: f32 = 30.0;
const MENU_CONTENT_Y: f32 = 120.0;
const MENU_ROW_HEIGHT: f32 = 50.0;
const MENU_LABEL_X: f32 = 220.0;
const MENU_VALUE_X: f32 = 700.0;

const COMMON_RESOLUTIONS: [(u32, u32); 5] = [
    (1280, 720),
    (1366, 768),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
];

// -- Interaction State Machine -----------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InteractionMode {
    Splash,
    Explore,
    VerbCoin,
    InventoryPanel,
    Dialog,
    ShowText,
    OptionsMenu,
}

/// Duration in seconds to show the splash screen.
const SPLASH_DURATION: f32 = 2.0;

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

/// Request sent from the main thread to the AI worker thread.
struct AIGenerationRequest {
    node_id: String,
    context: AIContext,
    max_tokens: u32,
}

/// Request sent from the main thread to the voice synthesis worker thread.
struct VoiceSynthRequest {
    node_id: String,
    text: String,
    voice_id: String,
    pitch: f32,
    speed: f32,
    format: AudioFormat,
}

/// Response sent from the voice synthesis worker thread back to the main thread.
struct VoiceSynthResponse {
    node_id: String,
    result: Result<TTSResult, TTSError>,
}

/// Response sent from the AI worker thread back to the main thread.
struct AIGenerationResponse {
    #[allow(dead_code)]
    node_id: String,
    result: Result<String, virelai_ai::AIError>,
}

// -- Texture helpers ---------------------------------------------------------

/// Read a project file, checking vpak first, then filesystem.
/// This is the indirection layer for future vpak-based asset loading.
#[allow(dead_code)]
fn read_project_file(
    relative_path: &str,
    vpak_reader: &mut Option<VpakReader>,
    project_root: &std::path::Path,
) -> Result<Vec<u8>, String> {
    // Try vpak first
    if let Some(reader) = vpak_reader.as_mut() {
        if let Some(data) = reader.read_entry(relative_path) {
            return Ok(data);
        }
    }
    // Fall back to filesystem
    let full_path = project_root.join(relative_path);
    std::fs::read(&full_path)
        .map_err(|e| format!("Failed to read {}: {e}", full_path.display()))
}

/// Resolve dialog text using localization.
/// Checks text_key against the string table first, then falls back to inline text.
fn resolve_dialog_text(
    text_key: Option<&str>,
    inline_text: Option<&str>,
    string_table: Option<&StringTable>,
) -> String {
    if let Some(key) = text_key {
        if let Some(table) = string_table {
            if let Some(translation) = table.get(key) {
                return translation.to_string();
            }
            log::warn!("Missing translation for key: {key}");
        }
    }
    inline_text.unwrap_or("").to_string()
}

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

// -- App ---------------------------------------------------------------------

struct App {
    config: WindowConfig,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    camera: Camera2D,
    input: InputState,
    event_bus: EventBus,
    should_quit: bool,
    splash_timer: f32,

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

    // AI dialog
    ai_request_tx: Option<mpsc::Sender<AIGenerationRequest>>,
    ai_response_rx: Option<mpsc::Receiver<AIGenerationResponse>>,
    waiting_for_ai: bool,
    ai_wait_start: Option<Instant>,
    ai_timeout_secs: u32,
    ai_max_tokens: u32,
    ai_config_enabled: bool,
    conversation_history: Vec<DialogTurn>,

    // Voice synthesis
    voice_request_tx: Option<mpsc::Sender<VoiceSynthRequest>>,
    voice_response_rx: Option<mpsc::Receiver<VoiceSynthResponse>>,
    voice_waiting: bool,
    current_visemes: Option<VisemeData>,
    voice_playback_start: Option<Instant>,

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
    ui_tex: usize,         // 1x1 white pixel (kept for misc uses)
    dialog_bg_tex: usize,  // 1x1 dark pixel for dialog/text box backgrounds
    ui_bar_tex: usize,     // 1x1 dark pixel for verb bar / UI panel backgrounds
    ui_highlight_tex: usize, // 1x1 lighter pixel for active button highlights

    // Options menu
    options_tab: usize,        // 0 = Display, 1 = Audio, 2 = Custom
    menu_overlay_tex: usize,   // 1x1 texture created from menu_theme.bg_color
    menu_panel_tex: usize,     // 1x1 texture created from menu_theme.panel_color

    // Debug overlay
    debug_overlay: DebugOverlay,
    debug_console: DebugConsole,
    perf_stats: PerfStats,
    debug_color_textures: Option<DebugColorTextures>,

    // Project context (None in fallback mode)
    project_ctx: Option<ProjectContext>,
    catalog: Option<AssetCatalog>,
    resolved_settings: Option<ResolvedSettings>,
    compress_saves: bool,
    watcher: Option<FileWatcher>,

    // Timing
    last_time: Instant,

    // Plugins
    #[allow(dead_code)]
    plugin_registry: PluginRegistry,

    // Localization
    string_table: Option<StringTable>,

    // Vpak archive (for distributable builds)
    #[allow(dead_code)]
    vpak_reader: Option<VpakReader>,

    // Python scripting
    script_runtime: Option<Box<dyn ScriptRuntime>>,
    script_draw_commands: Vec<ScriptDrawCommand>,
}

impl App {
    fn new(
        project_ctx: Option<ProjectContext>,
        catalog: Option<AssetCatalog>,
        resolved_settings: Option<ResolvedSettings>,
        compress_saves: bool,
        plugin_registry: PluginRegistry,
        string_table: Option<StringTable>,
    ) -> Self {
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
                EngineEvent::PluginLoaded { name, version } => {
                    log::info!("Plugin: {name} v{version}");
                }
                EngineEvent::PluginError { name, reason } => {
                    log::warn!("Plugin error ({name}): {reason}");
                }
                _ => {}
            }
            EventResult::Continue
        });

        // Scene, dialog, and item managers -- assets loaded later in resumed()
        let scene_manager = SceneManager::new();

        // Audio engine
        let audio_engine = match AudioEngine::new() {
            Ok(ae) => Some(ae),
            Err(e) => {
                log::warn!("Audio init failed: {e}");
                None
            }
        };

        // Emit plugin events
        for plugin in plugin_registry.list() {
            event_bus.emit(EngineEvent::PluginLoaded {
                name: plugin.manifest.name.clone(),
                version: plugin.manifest.version.clone(),
            });
        }

        let dialog_engine = DialogEngine::new();
        let item_registry = ItemRegistry::new();

        // Sprite sheet and animations
        let sprite_sheet = SpriteSheet::from_grid(256, 64, 64, 64);

        let idle_anim = Animation::new(
            vec![AnimFrame {
                frame_index: 0,
                duration: 1.0,
            }],
            true,
        );

        let walk_anim = Animation::new(
            vec![
                AnimFrame {
                    frame_index: 0,
                    duration: 0.15,
                },
                AnimFrame {
                    frame_index: 1,
                    duration: 0.15,
                },
                AnimFrame {
                    frame_index: 2,
                    duration: 0.15,
                },
                AnimFrame {
                    frame_index: 3,
                    duration: 0.15,
                },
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
            splash_timer: 0.0,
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
            mode: InteractionMode::Splash,
            verb_state: VerbState::new(),
            dialog_engine,
            dialog_state: None,
            ai_request_tx: None,
            ai_response_rx: None,
            waiting_for_ai: false,
            ai_wait_start: None,
            ai_timeout_secs: 5,
            ai_max_tokens: 200,
            ai_config_enabled: false,
            conversation_history: Vec::new(),
            voice_request_tx: None,
            voice_response_rx: None,
            voice_waiting: false,
            current_visemes: None,
            voice_playback_start: None,
            item_registry,
            inventory: Inventory::new(),
            selected_item: None,
            inv_selected_slot: None,
            bitmap_font: None,
            active_text_box: None,
            bg_tex: 0,
            sprite_tex: 0,
            ui_tex: 0,
            dialog_bg_tex: 0,
            ui_bar_tex: 0,
            ui_highlight_tex: 0,
            options_tab: 0,
            menu_overlay_tex: 0,
            menu_panel_tex: 0,
            debug_overlay: DebugOverlay::new(),
            debug_console: DebugConsole::new(),
            perf_stats: PerfStats::new(),
            debug_color_textures: None,
            project_ctx,
            catalog,
            resolved_settings,
            compress_saves,
            watcher: None,
            last_time: Instant::now(),
            plugin_registry,
            string_table,
            vpak_reader: None,
            script_runtime: None,
            script_draw_commands: Vec::new(),
        }
    }

    fn perform_save(&self, slot: usize) {
        use virelai_project::save::{SaveData, SaveManager, SaveMeta};

        let saves_dir = self
            .project_ctx
            .as_ref()
            .map(|ctx| ctx.saves_dir())
            .unwrap_or_else(|| std::path::PathBuf::from("saves"));

        let flags = self.flags.all_flags().clone();

        let data = SaveData {
            meta: SaveMeta {
                slot,
                timestamp: chrono_timestamp(),
                game_version: self
                    .project_ctx
                    .as_ref()
                    .map(|c| c.project_version().to_string())
                    .unwrap_or_else(|| "0.0.0".to_string()),
                engine_version: env!("CARGO_PKG_VERSION").to_string(),
            },
            current_room_id: self
                .scene_manager
                .current_room_id()
                .unwrap_or("")
                .to_string(),
            player_position: (self.player_pos.x, self.player_pos.y),
            flags,
            inventory: self.inventory.items().to_vec(),
        };

        match SaveManager::save(slot, &data, &saves_dir, self.compress_saves) {
            Ok(()) => log::info!("Saved to slot {slot}"),
            Err(e) => log::warn!("Save failed: {e}"),
        }
    }

    fn perform_load(&mut self, slot: usize) {
        use virelai_project::save::SaveManager;

        let saves_dir = self
            .project_ctx
            .as_ref()
            .map(|ctx| ctx.saves_dir())
            .unwrap_or_else(|| std::path::PathBuf::from("saves"));

        match SaveManager::load(slot, &saves_dir) {
            Ok(data) => {
                // Restore room
                if self.scene_manager.has_room(&data.current_room_id) {
                    self.scene_manager.set_current_room(&data.current_room_id);
                } else {
                    log::warn!(
                        "Save references room '{}' which is not loaded",
                        data.current_room_id
                    );
                    return;
                }

                // Restore player position
                self.player_pos = Vector2::new(data.player_position.0, data.player_position.1);

                // Restore flags
                self.flags = FlagStore::new();
                for (key, value) in &data.flags {
                    self.flags.set(key, *value);
                }

                // Restore inventory
                self.inventory = Inventory::new();
                for item_id in &data.inventory {
                    self.inventory.add(item_id);
                }

                // Rebuild room state
                self.setup_room();

                // Clear interaction state
                self.mode = InteractionMode::Explore;
                self.active_text_box = None;
                self.dialog_state = None;
                self.verb_state.coin_visible = false;
                self.pending_action = None;
                self.path_follower = None;

                log::info!("Loaded save slot {slot}");
            }
            Err(e) => log::warn!("Load failed: {e}"),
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
                script_hooks: hd.script_hooks.clone(),
            })
            .collect();
        self.hotspot_map = Some(HotspotMap::new(hotspots));

        self.path_follower = None;
        self.pending_action = None;

        // Create background texture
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
            renderer.set_clear_color(Color::new(cr, cg, cb, ca));
            self.bg_tex = renderer
                .create_texture_rgba(&bg_data, 64, 64)
                .expect("Failed to create bg texture");
        }

        // Set camera room bounds from walk area bounding box.
        // The camera will clamp to these bounds so the scene edges are never visible.
        // If the room has walk areas, use the full extent. Otherwise default to viewport size.
        if let Some(wa) = room.walk_areas.first() {
            let polygon = Polygon::from_tuples(&wa.polygon);
            let bb = polygon.bounding_box();
            // Room bounds extend from origin to the far edge of the walk area + margin
            // Use the larger of the walk area extent or viewport size
            let room_w = (bb.x + bb.width + 80.0).max(self.camera.viewport_size().x);
            let room_h = (bb.y + bb.height + 40.0).max(self.camera.viewport_size().y);
            self.camera.set_room_bounds(room_w, room_h);
        } else {
            // No walk area — lock camera (room is exactly viewport-sized)
            self.camera.set_room_bounds(
                self.camera.viewport_size().x,
                self.camera.viewport_size().y,
            );
        }

        log::info!("Room '{}' set up", room.id);
    }

    fn transition_to_room(&mut self, target_room_id: &str, exit_id: &str) {
        log::info!(
            "Transitioning to room '{}' via exit '{}'",
            target_room_id,
            exit_id
        );

        // Emit RoomExited for the old room
        if let Some(old_room_id) = self.scene_manager.current_room_id().map(|s| s.to_string()) {
            self.event_bus.emit(EngineEvent::RoomExited { room_id: old_room_id });
        }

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
            // Re-create dark background textures for UI
            let dark_bg = make_solid_texture(1, 1, 25, 25, 38, 230);
            self.dialog_bg_tex = renderer
                .create_texture_rgba(&dark_bg, 1, 1)
                .expect("Failed to re-create dialog bg texture");
            let bar_bg = make_solid_texture(1, 1, 40, 35, 50, 220);
            self.ui_bar_tex = renderer
                .create_texture_rgba(&bar_bg, 1, 1)
                .expect("Failed to re-create UI bar texture");
            let highlight = make_solid_texture(1, 1, 80, 70, 100, 200);
            self.ui_highlight_tex = renderer
                .create_texture_rgba(&highlight, 1, 1)
                .expect("Failed to re-create UI highlight texture");
        }

        // Re-create bitmap font (texture was cleared)
        if let Some(renderer) = &mut self.renderer {
            self.bitmap_font = Some(BitmapFont::new(renderer));
        }

        // Re-create debug color textures (clear_textures destroyed them)
        if let Some(renderer) = &mut self.renderer {
            self.debug_color_textures = Some(DebugColorTextures::new(renderer));
        }

        self.setup_room();

        // Reposition player
        if let Some(room) = self.scene_manager.current_room() {
            let mut placed = false;
            for exit in &room.exits {
                if exit.id != exit_id {
                    let (ex, ey, ew, eh) = exit.region;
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
                if let Some(wa) = room.walk_areas.first() {
                    let bb = Polygon::from_tuples(&wa.polygon).bounding_box();
                    self.player_pos = Vector2::new(
                        bb.x + bb.width / 2.0 - SPRITE_SIZE / 2.0,
                        bb.y + bb.height / 2.0 - SPRITE_SIZE / 2.0,
                    );
                }
            }
        }

        // Emit RoomEntered for the new room
        self.event_bus.emit(EngineEvent::RoomEntered { room_id: target_room_id.to_string() });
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
        self.hotspot_map.as_ref().and_then(|hmap| {
            hmap.hotspot_at(world_pos)
                .filter(|hs| self.is_hotspot_visible(hs))
        })
    }

    /// Apply a verb action to a hotspot after the player has walked there.
    fn apply_verb_to_hotspot(&mut self, hotspot_id: &str, verb: Verb) {
        let hotspot_data = self
            .hotspot_map
            .as_ref()
            .and_then(|hmap| hmap.by_id(hotspot_id))
            .map(|hs| {
                (
                    hs.actions.clone(),
                    hs.dialog_ref.clone(),
                    hs.pickup_item.clone(),
                    hs.name.clone(),
                )
            });

        let (actions, dialog_ref, pickup_item, _name) = match hotspot_data {
            Some(d) => d,
            None => return,
        };

        self.event_bus.emit(EngineEvent::HotspotInteracted {
            hotspot_id: hotspot_id.to_string(),
        });

        match verb {
            Verb::Look => {
                let text = actions
                    .get("look")
                    .cloned()
                    .unwrap_or_else(|| "Nothing special.".to_string());
                self.show_text(&text);
            }
            Verb::TalkTo => {
                if let Some(char_id) = dialog_ref {
                    self.start_dialog(&char_id);
                } else {
                    let text = actions
                        .get("talk")
                        .cloned()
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
                    let item_name = self
                        .item_registry
                        .get(&item_id)
                        .map(|d| d.name.clone())
                        .unwrap_or_else(|| "???".to_string());
                    self.show_text(&format!("Picked up: {}", item_name));
                } else {
                    let text = actions
                        .get("take")
                        .cloned()
                        .unwrap_or_else(|| "I can't take that.".to_string());
                    self.show_text(&text);
                }
            }
            Verb::Use => {
                if let Some(item_id) = &self.selected_item.clone() {
                    // Use selected item on hotspot
                    let use_result = self
                        .item_registry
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
                    let text = actions
                        .get("interact")
                        .cloned()
                        .unwrap_or_else(|| "Nothing happens.".to_string());
                    self.show_text(&text);
                }
            }
        }
    }

    fn show_text(&mut self, text: &str) {
        let tb = TextBox::new(Rect::new(140.0, 500.0, 1000.0, 120.0), text, FONT_SCALE);
        self.active_text_box = Some(tb);
        self.mode = InteractionMode::ShowText;
    }

    /// Push a dialog turn to conversation history, skipping if it duplicates the last entry.
    fn push_conversation_turn(&mut self, speaker: String, text: String) {
        let dominated = matches!(
            self.conversation_history.last(),
            Some(last) if last.speaker == speaker && last.text == text
        );
        if !dominated {
            self.conversation_history.push(DialogTurn { speaker, text });
        }
    }

    /// Send an AI generation request to the worker thread.
    /// Takes individual fields instead of &DialogNode to avoid borrow checker conflicts.
    fn send_ai_request(&mut self, node_id: String, node_constraints: Option<String>) {
        let character_id = match &self.dialog_state {
            Some(s) => s.character_id.clone(),
            None => return,
        };

        // Get AI profile from the dialog file
        let dialog_file = self.dialog_engine.get_dialog_file(&character_id);
        let (personality, speech_style, knowledge, secrets) = match dialog_file {
            Some(file) => match &file.ai_profile {
                Some(profile) => (
                    profile.personality.clone(),
                    profile.speech_style.clone(),
                    profile.knowledge.clone(),
                    profile.secrets.clone(),
                ),
                None => (String::new(), String::new(), vec![], vec![]),
            },
            None => (String::new(), String::new(), vec![], vec![]),
        };

        let context = AIContext {
            character_id,
            personality,
            speech_style,
            knowledge,
            secrets,
            conversation_history: self.conversation_history.clone(),
            game_flags: self.flags.all_flags().clone(),
            player_inventory: self.inventory.items().to_vec(),
            node_constraints,
        };

        if let Some(ref tx) = self.ai_request_tx {
            let _ = tx.send(AIGenerationRequest {
                node_id: node_id.clone(),
                context,
                max_tokens: self.ai_max_tokens,
            });
            self.waiting_for_ai = true;
            self.ai_wait_start = Some(Instant::now());
            self.event_bus.emit(EngineEvent::AIGenerationStarted {
                node_id,
            });
        }
    }

    fn handle_ai_success(&mut self, text: &str) {
        self.waiting_for_ai = false;
        self.ai_wait_start = None;

        // Extract state data before mutable borrows
        let (char_id, node_id) = match &self.dialog_state {
            Some(s) => (s.character_id.clone(), s.current_node_id.clone()),
            None => return,
        };

        // Add to conversation history (dedup guard)
        self.push_conversation_turn(char_id.clone(), text.to_string());

        // Display the generated text
        let tb = TextBox::new(
            Rect::new(140.0, 480.0, 1000.0, 140.0),
            text,
            FONT_SCALE,
        );
        self.active_text_box = Some(tb);

        // Emit DialogNodeReached with the generated text
        self.event_bus.emit(EngineEvent::DialogNodeReached {
            node_id: node_id.clone(),
            text: text.to_string(),
        });

        // Trigger voice synthesis for AI-generated text
        self.trigger_voice_for_node(&node_id, text, &char_id);
    }

    fn handle_ai_failure(&mut self, reason: &str) {
        self.waiting_for_ai = false;
        self.ai_wait_start = None;

        // Extract state data before mutable borrows
        let (char_id, node_id) = match &self.dialog_state {
            Some(s) => (s.character_id.clone(), s.current_node_id.clone()),
            None => return,
        };

        // Get fallback text from the current node
        let fallback = self.dialog_engine
            .get_node(&char_id, &node_id)
            .and_then(|node| node.fallback.clone());
        let text = fallback.unwrap_or_else(|| "...".to_string());

        // Add to conversation history (dedup guard)
        self.push_conversation_turn(char_id, text.clone());

        self.event_bus.emit(EngineEvent::AIGenerationFailed {
            node_id,
            reason: reason.to_string(),
        });

        // Display fallback
        let tb = TextBox::new(
            Rect::new(140.0, 480.0, 1000.0, 140.0),
            &text,
            FONT_SCALE,
        );
        self.active_text_box = Some(tb);
    }

    /// Trigger voice synthesis for a dialog node's text.
    ///
    /// Checks for a pre-recorded voice_file first, then falls back to TTS
    /// synthesis via the background voice thread if enabled.
    fn trigger_voice_for_node(&mut self, node_id: &str, text: &str, character_id: &str) {
        // Check for pre-recorded voice file on the node
        let voice_file = self.dialog_engine
            .get_node(character_id, node_id)
            .and_then(|n| n.voice_file.clone());

        if let Some(ref voice_path) = voice_file {
            // Play pre-recorded file
            let project_root = self.project_ctx.as_ref()
                .map(|ctx| ctx.root().to_path_buf());
            if let Some(root) = project_root {
                let full_path = root.join("audio").join("voices").join(voice_path.as_str());
                if let Some(ref mut ae) = self.audio_engine {
                    if let Err(e) = ae.play_voice_file(&full_path) {
                        log::warn!("Failed to play voice file {}: {e}", full_path.display());
                    }
                }
            }
            return;
        }

        // No voice file -- try TTS synthesis if enabled
        if let Some(ref tx) = self.voice_request_tx {
            // Get the character's voice profile from the dialog file
            let voice_profile = self.dialog_engine
                .get_dialog_file(character_id)
                .and_then(|f| f.voice_profile.clone());

            let profile = match voice_profile {
                Some(vp) if !vp.voice_id.is_empty() => vp,
                _ => return, // No voice profile configured, stay text-only
            };

            let request = VoiceSynthRequest {
                node_id: node_id.to_string(),
                text: text.to_string(),
                voice_id: profile.voice_id,
                pitch: profile.pitch,
                speed: profile.speed,
                format: AudioFormat::RawPcm,
            };

            if tx.send(request).is_ok() {
                self.voice_waiting = true;
                self.event_bus.emit(EngineEvent::VoiceSynthStarted {
                    node_id: node_id.to_string(),
                });
            }
        }
    }

    /// Stop any current voice playback (called when player advances dialog).
    fn stop_current_voice(&mut self) {
        if let Some(ref mut ae) = self.audio_engine {
            ae.stop_voice();
        }
        self.voice_waiting = false;
        self.current_visemes = None;
        self.voice_playback_start = None;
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
            self.conversation_history.clear();
            self.mode = InteractionMode::Explore;
            return;
        }

        let char_id_for_voice = state.character_id.clone();
        let node_id_for_voice = state.current_node_id.clone();

        let node = self
            .dialog_engine
            .get_node(&state.character_id, &state.current_node_id)
            .cloned();

        if let Some(node) = node {
            let display_text = resolve_dialog_text(
                node.text_key.as_deref(),
                node.text.as_deref(),
                self.string_table.as_ref(),
            );

            self.event_bus.emit(EngineEvent::DialogNodeReached {
                node_id: node.id.clone(),
                text: display_text.clone(),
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
                    // Track in conversation history (dedup guard)
                    if let Some(ref state) = self.dialog_state {
                        let char_id = state.character_id.clone();
                        self.push_conversation_turn(char_id, display_text.clone());
                    }
                    let tb = TextBox::new(
                        Rect::new(140.0, 480.0, 1000.0, 140.0),
                        &display_text,
                        FONT_SCALE,
                    );
                    self.active_text_box = Some(tb);
                    // Trigger voice synthesis (text displayed immediately, voice plays async)
                    self.trigger_voice_for_node(&node_id_for_voice, &display_text, &char_id_for_voice);
                }
                NodeType::Choice => {
                    let available = self.dialog_engine.available_choices(&node, &self.flags);
                    if available.is_empty() {
                        // All choices filtered out -- end dialog
                        if let Some(ds) = &mut self.dialog_state {
                            ds.finished = true;
                        }
                        self.update_dialog_text_box();
                        return;
                    }
                    let choice_texts: Vec<String> = available.iter().map(|(_, c)| {
                        resolve_dialog_text(
                            c.text_key.as_deref(),
                            Some(&c.text),
                            self.string_table.as_ref(),
                        )
                    }).collect();
                    let tb = TextBox::with_choices(
                        Rect::new(140.0, 350.0, 1000.0, 280.0),
                        &display_text,
                        &choice_texts,
                        FONT_SCALE,
                    );
                    self.active_text_box = Some(tb);
                }
                NodeType::Ai => {
                    if self.ai_config_enabled && node.enabled {
                        // Trigger AI generation
                        if !self.waiting_for_ai {
                            let node_id = node.id.clone();
                            let node_constraints = node.constraints.clone();
                            self.send_ai_request(node_id, node_constraints);
                        }
                        // Display thinking animation placeholder
                        let tb = TextBox::new(
                            Rect::new(140.0, 480.0, 1000.0, 140.0),
                            "...",
                            FONT_SCALE,
                        );
                        self.active_text_box = Some(tb);
                    } else {
                        // AI disabled or node disabled -- use fallback
                        let text = node.fallback.as_deref().unwrap_or("...");
                        // Track in conversation history (dedup guard)
                        if let Some(ref state) = self.dialog_state {
                            let char_id = state.character_id.clone();
                            self.push_conversation_turn(char_id, text.to_string());
                        }
                        let tb = TextBox::new(
                            Rect::new(140.0, 480.0, 1000.0, 140.0),
                            text,
                            FONT_SCALE,
                        );
                        self.active_text_box = Some(tb);
                    }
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
        let (node_type, char_id, node_id) = match &self.dialog_state {
            Some(s) => {
                let nt = self.dialog_engine
                    .get_node(&s.character_id, &s.current_node_id)
                    .map(|n| n.node_type);
                (nt, s.character_id.clone(), s.current_node_id.clone())
            }
            None => return,
        };

        match node_type {
            Some(NodeType::Say) | Some(NodeType::Ai) => {
                // Stop any current voice playback before advancing
                self.stop_current_voice();
                // Click to advance
                if let Some(ds) = &mut self.dialog_state {
                    ds.advance(0, &self.dialog_engine);
                }
                self.update_dialog_text_box();
            }
            Some(NodeType::Choice) => {
                // Stop any current voice playback before making a choice
                self.stop_current_voice();
                // Check if click is on a choice
                if let Some(tb) = &self.active_text_box {
                    if let Some(display_idx) = tb.choice_at_click(screen_pos) {
                        // Map display index back to original choice index
                        let node = self.dialog_engine.get_node(&char_id, &node_id);
                        if let Some(node) = node {
                            let available =
                                self.dialog_engine.available_choices(node, &self.flags);
                            if let Some(&(original_idx, choice)) = available.get(display_idx) {
                                // Track player choice in conversation history (dedup guard)
                                self.push_conversation_turn("player".to_string(), choice.text.clone());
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
                // Node not found -- close dialog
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
        if screen_pos.x < INV_PANEL_X
            || screen_pos.x > INV_PANEL_X + INV_PANEL_W
            || screen_pos.y < INV_PANEL_Y
            || screen_pos.y > INV_PANEL_Y + INV_PANEL_H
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
        // Check if click is outside the panel -- close it
        if screen_pos.x < INV_PANEL_X
            || screen_pos.x > INV_PANEL_X + INV_PANEL_W
            || screen_pos.y < INV_PANEL_Y
            || screen_pos.y > INV_PANEL_Y + INV_PANEL_H
        {
            self.mode = InteractionMode::Explore;
            // If an item was selected in the inventory, carry it out
            if let Some(slot) = self.inv_selected_slot {
                let items = self.inventory.items();
                if let Some(item_id) = items.get(slot) {
                    self.selected_item = Some(item_id.clone());
                    self.verb_state.active_verb = Verb::Use;
                }
            }
            self.inv_selected_slot = None;
            return;
        }

        if let Some(slot_idx) = self.inventory_slot_click(screen_pos) {
            let items = self.inventory.items().to_vec();
            if let Some(prev_slot) = self.inv_selected_slot {
                if prev_slot == slot_idx {
                    // Click same slot -- deselect
                    self.inv_selected_slot = None;
                } else {
                    // Click different slot -- try combination
                    let item_a = items[prev_slot].clone();
                    let item_b = items[slot_idx].clone();
                    let combo = self
                        .item_registry
                        .find_combination(&item_a, &item_b)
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
                let desc = self
                    .item_registry
                    .get(item_id)
                    .map(|d| d.description.clone())
                    .unwrap_or_else(|| "???".to_string());
                self.show_text(&desc);
            }
        }
    }

    /// Build an EngineContextSnapshot for Python API access.
    fn build_engine_snapshot(&self) -> EngineContextSnapshot {
        EngineContextSnapshot {
            flags: self.flags.all_flags().iter().map(|(k, v)| (k.clone(), *v)).collect(),
            inventory: self.inventory.items().to_vec(),
            dialog_active: self.dialog_state.is_some(),
            dialog_node: None, // simplified for now
            current_room: self.scene_manager.current_room_id().unwrap_or("").to_string(),
            hotspots: self.hotspot_map.as_ref()
                .map(|hm| hm.iter().map(|h| (h.id.clone(), h.name.clone())).collect())
                .unwrap_or_default(),
            camera_position: (self.camera.position().x, self.camera.position().y),
            animation_state: self.anim_state.current_state().to_string(),
            player_position: (self.player_pos.x, self.player_pos.y),
        }
    }

    /// Apply a ScriptAction from Python to game state.
    fn apply_script_action(&mut self, action: ScriptAction) {
        match action {
            ScriptAction::SetFlag { key, value } => self.flags.set(&key, value),
            ScriptAction::AddItem { item_id } => self.inventory.add(&item_id),
            ScriptAction::RemoveItem { item_id } => { self.inventory.remove(&item_id); },
            ScriptAction::StartDialog { character_id, start_node } => {
                self.dialog_state = self.dialog_engine.start_dialog(&character_id, &start_node);
                if self.dialog_state.is_some() {
                    self.mode = InteractionMode::Dialog;
                }
            },
            ScriptAction::GoToRoom { room_id } => {
                self.transition_to_room(&room_id, "script");
            },
            ScriptAction::SetPlayerPosition { x, y } => {
                self.player_pos = Vector2::new(x, y);
            },
            ScriptAction::WalkPlayerTo { x, y } => {
                if let Some(grid) = &self.walk_grid {
                    let start = Vector2::new(
                        self.player_pos.x + SPRITE_SIZE / 2.0,
                        self.player_pos.y + SPRITE_SIZE / 2.0,
                    );
                    if let Some(path) = grid.find_path(start, Vector2::new(x, y)) {
                        self.path_follower = Some(PathFollower::new(path, PLAYER_SPEED));
                    }
                }
            },
            ScriptAction::SetCameraPosition { x, y } => self.camera.set_position(Vector2::new(x, y)),
            ScriptAction::SetCameraFollowSpeed { speed } => self.camera.set_follow_speed(speed),
            ScriptAction::PlayMusic { path } => {
                if let Some(audio) = &mut self.audio_engine {
                    let _ = audio.play_music(std::path::Path::new(&path));
                }
            },
            ScriptAction::StopMusic => {
                if let Some(audio) = &mut self.audio_engine {
                    audio.stop_music();
                }
            },
            ScriptAction::SetAnimationState { state_name } => self.anim_state.set_state(&state_name),
            ScriptAction::DrawText { text, x, y, scale, color } => {
                self.script_draw_commands.push(ScriptDrawCommand::Text { text, x, y, scale, color });
            },
            ScriptAction::DrawRect { x, y, w, h, color } => {
                self.script_draw_commands.push(ScriptDrawCommand::Rect { x, y, w, h, color });
            },
            ScriptAction::ClearDrawing => self.script_draw_commands.clear(),
            ScriptAction::Log { message } => log::info!("[script] {}", message),
        }
    }

    /// Build a ConsoleContext snapshot from current game state.
    fn build_console_context(&self) -> ConsoleContext {
        let all_flags: Vec<(String, bool)> = self.flags.all_flags()
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();

        let hotspot_names: Vec<(String, String)> = self.hotspot_map
            .as_ref()
            .map(|hm| hm.iter().map(|hs| (hs.id.clone(), hs.name.clone())).collect())
            .unwrap_or_default();

        ConsoleContext {
            all_flags,
            inventory_items: self.inventory.items().to_vec(),
            room_id: self.scene_manager.current_room_id().unwrap_or("").to_string(),
            hotspot_names,
            player_pos: (self.player_pos.x, self.player_pos.y),
            perf: self.perf_stats,
            completion_candidates: self.build_completion_candidates(),
        }
    }

    /// Build tab completion candidates from all known names.
    fn build_completion_candidates(&self) -> Vec<String> {
        let mut candidates: Vec<String> = COMMAND_NAMES.iter().map(|s| s.to_string()).collect();
        // Add flag names
        for key in self.flags.all_flags().keys() {
            candidates.push(key.clone());
        }
        // Add inventory item IDs
        for item_id in self.inventory.items() {
            candidates.push(item_id.clone());
        }
        // Add room IDs
        for room_id in self.scene_manager.room_ids() {
            candidates.push(room_id);
        }
        candidates
    }

    /// Apply a ConsoleAction to game state.
    fn apply_console_action(&mut self, action: ConsoleAction) {
        match action {
            ConsoleAction::None => {}
            ConsoleAction::SetFlag { key, value } => {
                self.flags.set(&key, value);
                self.debug_console.push_output(&format!("Set flag '{}' = {}", key, value));
            }
            ConsoleAction::AddItem { item_id } => {
                self.inventory.add(&item_id);
                self.debug_console.push_output(&format!("Added item '{}'", item_id));
            }
            ConsoleAction::RemoveItem { item_id } => {
                self.inventory.remove(&item_id);
                self.debug_console.push_output(&format!("Removed item '{}'", item_id));
            }
            ConsoleAction::Teleport { x, y } => {
                self.player_pos = Vector2::new(x, y);
                self.path_follower = None;
                self.debug_console.push_output(&format!("Teleported to ({}, {})", x, y));
            }
            ConsoleAction::ChangeRoom { room_id } => {
                if self.scene_manager.has_room(&room_id) {
                    self.transition_to_room(&room_id, "console");
                    self.debug_console.push_output(&format!("Changed to room '{}'", room_id));
                } else {
                    self.debug_console.push_output(&format!("Room '{}' not found", room_id));
                }
            }
            ConsoleAction::ForceReload => {
                self.setup_room();
                self.debug_console.push_output("Assets reloaded");
            }
            ConsoleAction::Save { slot } => {
                self.perform_save(slot);
                self.debug_console.push_output(&format!("Saved to slot {}", slot));
            }
            ConsoleAction::Load { slot } => {
                self.perform_load(slot);
                self.debug_console.push_output(&format!("Loaded from slot {}", slot));
            }
            ConsoleAction::ToggleOverlay { overlay_type } => {
                if self.debug_overlay.toggle(&overlay_type) {
                    self.debug_console.push_output(&format!("Toggled overlay '{}'", overlay_type));
                } else {
                    self.debug_console.push_output(&format!(
                        "Unknown overlay type '{}'. Valid: hotspots, walkgrid, walkareas, exits, perf, player",
                        overlay_type
                    ));
                }
            }
            ConsoleAction::PyEval { code } => {
                if let Some(runtime) = &mut self.script_runtime {
                    match runtime.evaluate(&code) {
                        Ok(result) => self.debug_console.push_output(&result),
                        Err(e) => self.debug_console.push_output(&format!("Error: {e}")),
                    }
                } else {
                    self.debug_console.push_output("Python scripting not available");
                }
            }
            ConsoleAction::PyExec { code } => {
                // Build snapshot for API access
                let snapshot = self.build_engine_snapshot();
                virelai_script::pyo3_runtime::set_snapshot(snapshot);

                if let Some(runtime) = &mut self.script_runtime {
                    match runtime.execute(&code) {
                        Ok(actions) => {
                            self.debug_console.push_output("OK");
                            for action in actions {
                                self.apply_script_action(action);
                            }
                        }
                        Err(e) => self.debug_console.push_output(&format!("Error: {e}")),
                    }
                } else {
                    self.debug_console.push_output("Python scripting not available");
                }

                virelai_script::pyo3_runtime::clear_snapshot();
            }
        }
    }
}

// -- Free-standing draw helpers ----------------------------------------------
// These are free functions (not methods on App) so that they can borrow
// individual fields without conflicting with the `&mut self.renderer` borrow.

/// Draw the verb bar.
fn draw_verb_bar(
    renderer: &mut Renderer,
    font: &BitmapFont,
    verb_state: &VerbState,
    bar_tex: usize,
    highlight_tex: usize,
) {
    let verbs = [
        (Verb::Look, "Look"),
        (Verb::Take, "Take"),
        (Verb::Use, "Use"),
        (Verb::TalkTo, "Talk"),
    ];

    // Bar background (dark)
    renderer.draw(DrawCommand {
        texture_index: bar_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(0.0, VERB_BAR_Y),
        size: Vector2::new(1280.0, VERB_BAR_HEIGHT),
        depth: 950.0,
        scroll_factor: 0.0,
    });

    for (i, (verb, label)) in verbs.iter().enumerate() {
        let bx = i as f32 * VERB_BTN_WIDTH;
        let is_active = verb_state.active_verb == *verb;

        // Button highlight (lighter)
        if is_active {
            renderer.draw(DrawCommand {
                texture_index: highlight_tex,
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
            0.0,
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
        0.0,
    );
}

/// Draw the verb coin.
fn draw_verb_coin(
    renderer: &mut Renderer,
    font: &BitmapFont,
    verb_state: &VerbState,
    bar_tex: usize,
) {
    let cx = verb_state.coin_position.x;
    let cy = verb_state.coin_position.y;

    // Background circle (approximated with a square)
    renderer.draw(DrawCommand {
        texture_index: bar_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(cx - VERB_COIN_RADIUS, cy - VERB_COIN_RADIUS),
        size: Vector2::new(VERB_COIN_RADIUS * 2.0, VERB_COIN_RADIUS * 2.0),
        depth: 970.0,
        scroll_factor: 0.0,
    });

    // Labels in diamond arrangement
    let offset = 40.0;
    font.draw_text(
        renderer,
        "Look",
        Vector2::new(cx - 16.0, cy - offset - 8.0),
        Color::WHITE,
        FONT_SCALE,
        971.0,
        0.0,
    );
    font.draw_text(
        renderer,
        "Take",
        Vector2::new(cx - offset - 24.0, cy - 8.0),
        Color::WHITE,
        FONT_SCALE,
        971.0,
        0.0,
    );
    font.draw_text(
        renderer,
        "Use",
        Vector2::new(cx + offset - 8.0, cy - 8.0),
        Color::WHITE,
        FONT_SCALE,
        971.0,
        0.0,
    );
    font.draw_text(
        renderer,
        "Talk",
        Vector2::new(cx - 16.0, cy + offset - 8.0),
        Color::WHITE,
        FONT_SCALE,
        971.0,
        0.0,
    );
}

/// Draw the inventory panel.
fn draw_inventory_panel(
    renderer: &mut Renderer,
    font: &BitmapFont,
    inventory: &Inventory,
    item_registry: &ItemRegistry,
    inv_selected_slot: Option<usize>,
    bar_tex: usize,
    highlight_tex: usize,
) {
    // Panel background
    renderer.draw(DrawCommand {
        texture_index: bar_tex,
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
        0.0,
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

        // Slot background (highlighted if selected)
        renderer.draw(DrawCommand {
            texture_index: if is_selected { highlight_tex } else { bar_tex },
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: Vector2::new(sx, sy),
            size: Vector2::new(INV_SLOT_SIZE, INV_SLOT_SIZE),
            depth: if is_selected { 962.0 } else { 961.5 },
            scroll_factor: 0.0,
        });

        // Item name
        let name = item_registry
            .get(item_id)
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
            0.0,
        );
    }
}

/// Draw the options menu overlay.
#[allow(clippy::too_many_arguments)]
fn draw_options_menu(
    renderer: &mut Renderer,
    font: &BitmapFont,
    ui_tex: usize,
    menu_overlay_tex: usize,
    menu_panel_tex: usize,
    active_tab: usize,
    resolved: &ResolvedSettings,
    custom_defs: &[virelai_project::config::CustomSettingDef],
    menu_theme: &MenuTheme,
    supported_locales: &[String],
    current_locale: &str,
) {
    // Dark overlay background
    renderer.draw(DrawCommand {
        texture_index: menu_overlay_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(0.0, 0.0),
        size: Vector2::new(1280.0, 720.0),
        depth: 970.0,
        scroll_factor: 0.0,
    });

    // Panel background
    renderer.draw(DrawCommand {
        texture_index: menu_panel_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(MENU_PANEL_X, MENU_PANEL_Y),
        size: Vector2::new(MENU_PANEL_W, MENU_PANEL_H),
        depth: 971.0,
        scroll_factor: 0.0,
    });

    let font_scale = menu_theme.font_scale;

    // Tab labels
    let tabs = ["Display", "Audio", "Custom"];
    let tab_width = 120.0;
    for (i, label) in tabs.iter().enumerate() {
        let tx = MENU_PANEL_X + 20.0 + i as f32 * tab_width;
        let color = if i == active_tab {
            Color::new(1.0, 0.85, 0.2, 1.0)
        } else {
            Color::WHITE
        };
        font.draw_text(renderer, label, Vector2::new(tx, MENU_TAB_Y), color, font_scale, 973.0, 0.0);
    }

    // Content based on active tab
    match active_tab {
        0 => draw_display_tab(renderer, font, ui_tex, resolved, font_scale, supported_locales, current_locale),
        1 => draw_audio_tab(renderer, font, ui_tex, resolved, font_scale),
        2 => draw_custom_tab(renderer, font, ui_tex, resolved, custom_defs, font_scale),
        _ => {}
    }

    // Quit button at bottom
    let quit_y = MENU_PANEL_Y + MENU_PANEL_H - 50.0;
    font.draw_text(
        renderer,
        "[ Quit Game ]",
        Vector2::new(MENU_LABEL_X, quit_y),
        Color::new(1.0, 0.4, 0.4, 1.0),
        font_scale,
        973.0,
        0.0,
    );
}

fn draw_display_tab(
    renderer: &mut Renderer,
    font: &BitmapFont,
    _ui_tex: usize,
    resolved: &ResolvedSettings,
    font_scale: f32,
    supported_locales: &[String],
    current_locale: &str,
) {
    let mut y = MENU_CONTENT_Y;

    // Resolution
    font.draw_text(renderer, "Resolution:", Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0, 0.0);
    let res_text = format!("< {}x{} >", resolved.display_width(), resolved.display_height());
    font.draw_text(renderer, &res_text, Vector2::new(MENU_VALUE_X, y), Color::WHITE, font_scale, 973.0, 0.0);
    y += MENU_ROW_HEIGHT;

    // Fullscreen
    font.draw_text(renderer, "Fullscreen:", Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0, 0.0);
    let fs_text = if resolved.fullscreen() { "ON" } else { "OFF" };
    font.draw_text(renderer, fs_text, Vector2::new(MENU_VALUE_X, y), Color::WHITE, font_scale, 973.0, 0.0);
    y += MENU_ROW_HEIGHT;

    // Language (only shown when more than 1 locale is supported)
    if supported_locales.len() > 1 {
        font.draw_text(renderer, "Language:", Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0, 0.0);
        let lang_text = format!("< {} >", current_locale);
        font.draw_text(renderer, &lang_text, Vector2::new(MENU_VALUE_X, y), Color::WHITE, font_scale, 973.0, 0.0);
    }
}

fn draw_audio_tab(
    renderer: &mut Renderer,
    font: &BitmapFont,
    ui_tex: usize,
    resolved: &ResolvedSettings,
    font_scale: f32,
) {
    let mut y = MENU_CONTENT_Y;

    // Music Volume
    font.draw_text(renderer, "Music Volume:", Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0, 0.0);
    draw_slider(renderer, font, ui_tex, MENU_VALUE_X, y, resolved.music_volume(), 100, font_scale);
    y += MENU_ROW_HEIGHT;

    // SFX Volume
    font.draw_text(renderer, "SFX Volume:", Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0, 0.0);
    draw_slider(renderer, font, ui_tex, MENU_VALUE_X, y, resolved.sfx_volume(), 100, font_scale);
    y += MENU_ROW_HEIGHT;

    // Voice Volume
    font.draw_text(renderer, "Voice Volume:", Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0, 0.0);
    draw_slider(renderer, font, ui_tex, MENU_VALUE_X, y, resolved.voice_volume(), 100, font_scale);
}

fn draw_custom_tab(
    renderer: &mut Renderer,
    font: &BitmapFont,
    ui_tex: usize,
    resolved: &ResolvedSettings,
    custom_defs: &[virelai_project::config::CustomSettingDef],
    font_scale: f32,
) {
    use virelai_project::settings::SettingValue;
    let mut y = MENU_CONTENT_Y;

    for def in custom_defs {
        font.draw_text(renderer, &format!("{}:", def.name), Vector2::new(MENU_LABEL_X, y), Color::WHITE, font_scale, 973.0, 0.0);

        match def.setting_type.as_str() {
            "toggle" => {
                let val = match resolved.get_custom(&def.id) {
                    Some(SettingValue::Bool(b)) => b,
                    _ => false,
                };
                let text = if val { "ON" } else { "OFF" };
                font.draw_text(renderer, text, Vector2::new(MENU_VALUE_X, y), Color::WHITE, font_scale, 973.0, 0.0);
            }
            "slider" => {
                let val = match resolved.get_custom(&def.id) {
                    Some(SettingValue::Int(n)) => n as u32,
                    _ => 0,
                };
                let max = def.max.unwrap_or(10) as u32;
                draw_slider(renderer, font, ui_tex, MENU_VALUE_X, y, val, max, font_scale);
            }
            "choice" => {
                let val = match resolved.get_custom(&def.id) {
                    Some(SettingValue::Text(s)) => s,
                    _ => String::new(),
                };
                let text = format!("< {} >", val);
                font.draw_text(renderer, &text, Vector2::new(MENU_VALUE_X, y), Color::WHITE, font_scale, 973.0, 0.0);
            }
            _ => {}
        }

        y += MENU_ROW_HEIGHT;
    }

    if custom_defs.is_empty() {
        font.draw_text(renderer, "(No custom settings)", Vector2::new(MENU_LABEL_X, y), Color::new(0.6, 0.6, 0.6, 1.0), font_scale, 973.0, 0.0);
    }
}

/// Draw a horizontal slider bar with numeric value.
#[allow(clippy::too_many_arguments)]
fn draw_slider(
    renderer: &mut Renderer,
    font: &BitmapFont,
    ui_tex: usize,
    x: f32,
    y: f32,
    value: u32,
    max: u32,
    font_scale: f32,
) {
    let bar_width = 150.0;
    let bar_height = 12.0;
    let bar_y = y + 6.0;
    let fill_ratio = if max > 0 { value as f32 / max as f32 } else { 0.0 };

    // Background bar (dark)
    renderer.draw(DrawCommand {
        texture_index: ui_tex,
        src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
        position: Vector2::new(x, bar_y),
        size: Vector2::new(bar_width, bar_height),
        depth: 973.0,
        scroll_factor: 0.0,
    });

    // Filled portion
    if fill_ratio > 0.0 {
        renderer.draw(DrawCommand {
            texture_index: ui_tex,
            src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            position: Vector2::new(x + 1.0, bar_y + 1.0),
            size: Vector2::new((bar_width - 2.0) * fill_ratio, bar_height - 2.0),
            depth: 974.0,
            scroll_factor: 0.0,
        });
    }

    // Numeric label
    let label = format!("{}", value);
    font.draw_text(renderer, &label, Vector2::new(x + bar_width + 10.0, y), Color::WHITE, font_scale, 973.0, 0.0);
}

/// Draw the cursor verb indicator dot.
fn draw_cursor_indicator(
    renderer: &mut Renderer,
    verb_state: &VerbState,
    screen_mouse: Vector2,
    ui_tex: usize,
) {
    let color_data = match verb_state.active_verb {
        Verb::Look => (80, 80, 255, 200),     // Blue
        Verb::Take => (80, 255, 80, 200),      // Green
        Verb::Use => (255, 255, 80, 200),      // Yellow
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

        let win =
            window::create_window(event_loop, &self.config).expect("Failed to create window");

        // Set window icon (embedded at compile time)
        {
            const LOGO_PNG: &[u8] = include_bytes!("../assets/branding/virelai-logo.png");
            if let Ok(img) = image::load_from_memory(LOGO_PNG) {
                let rgba = img.to_rgba8();
                let (w, h) = (rgba.width(), rgba.height());
                if let Ok(icon) = winit::window::Icon::from_rgba(rgba.into_raw(), w, h) {
                    win.set_window_icon(Some(icon));
                }
            }
        }

        let win = Arc::new(win);

        let size = win.inner_size();
        self.camera.resize(size.width as f32, size.height as f32);

        self.window = Some(win.clone());

        let renderer = pollster::block_on(Renderer::new(win, Color::new(0.05, 0.05, 0.12, 1.0)))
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

        // Create dark background textures for UI
        if let Some(renderer) = &mut self.renderer {
            let dark_bg = make_solid_texture(1, 1, 25, 25, 38, 230);
            self.dialog_bg_tex = renderer
                .create_texture_rgba(&dark_bg, 1, 1)
                .expect("Failed to create dialog bg texture");
            let bar_bg = make_solid_texture(1, 1, 40, 35, 50, 220);
            self.ui_bar_tex = renderer
                .create_texture_rgba(&bar_bg, 1, 1)
                .expect("Failed to create UI bar texture");
            let highlight = make_solid_texture(1, 1, 80, 70, 100, 200);
            self.ui_highlight_tex = renderer
                .create_texture_rgba(&highlight, 1, 1)
                .expect("Failed to create UI highlight texture");
        }

        // Create bitmap font
        // TODO: Support custom font atlas via BitmapFont::from_atlas() when available.
        // For now, always use the built-in pixel font.
        if let Some(renderer) = &mut self.renderer {
            self.bitmap_font = Some(BitmapFont::new(renderer));
        }

        // Create debug overlay color textures
        if let Some(renderer) = &mut self.renderer {
            self.debug_color_textures = Some(DebugColorTextures::new(renderer));
        }

        // Load assets from project catalog (or fallback to test paths)
        if let Some(ref catalog) = self.catalog {
            // Load rooms from catalog
            for entry in catalog.list(AssetType::Room) {
                match self.scene_manager.load_room_from_file(&entry.path) {
                    Ok(id) => log::info!("Loaded room: {id} from {}", entry.relative_path),
                    Err(e) => log::warn!("Failed to load room {}: {e}", entry.relative_path),
                }
            }

            // Load dialogs from catalog
            for entry in catalog.list(AssetType::Dialog) {
                match self.dialog_engine.load_file(&entry.path) {
                    Ok(id) => log::info!("Loaded dialog: {id} from {}", entry.relative_path),
                    Err(e) => log::warn!("Failed to load dialog {}: {e}", entry.relative_path),
                }
            }

            // Load items from catalog
            for entry in catalog.list(AssetType::Item) {
                match self.item_registry.load_file(&entry.path) {
                    Ok(id) => log::info!("Loaded item: {id} from {}", entry.relative_path),
                    Err(e) => log::warn!("Failed to load item {}: {e}", entry.relative_path),
                }
            }
        } else {
            // Fallback: scan test directories for assets
            let test_rooms = std::path::Path::new("test_rooms");
            if test_rooms.is_dir() {
                for entry in std::fs::read_dir(test_rooms).into_iter().flatten().flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("ron") {
                        match self.scene_manager.load_room_from_file(&path) {
                            Ok(id) => log::info!("Fallback loaded room: {id}"),
                            Err(e) => log::warn!("Failed to load room {}: {e}", path.display()),
                        }
                    }
                }
            }
            let test_dialogs = std::path::Path::new("test_data/dialogs");
            if test_dialogs.is_dir() {
                for entry in std::fs::read_dir(test_dialogs).into_iter().flatten().flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                        match self.dialog_engine.load_file(&path) {
                            Ok(id) => log::info!("Fallback loaded dialog: {id}"),
                            Err(e) => log::warn!("Failed to load dialog {}: {e}", path.display()),
                        }
                    }
                }
            }
            let test_items = std::path::Path::new("test_data/items");
            if test_items.is_dir() {
                for entry in std::fs::read_dir(test_items).into_iter().flatten().flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                        match self.item_registry.load_file(&path) {
                            Ok(id) => log::info!("Fallback loaded item: {id}"),
                            Err(e) => log::warn!("Failed to load item {}: {e}", path.display()),
                        }
                    }
                }
            }
        }

        // Set the starting room
        if let Some(ref ctx) = self.project_ctx {
            let start = ctx.start_room();
            if !start.is_empty() {
                self.scene_manager.set_current_room(start);
            } else if self.scene_manager.room_count() > 0 {
                // No start room specified -- pick first loaded room
                self.scene_manager.set_current_room("tavern");
            }
        } else {
            self.scene_manager.set_current_room("tavern");
        }

        log::info!(
            "Loaded {} rooms, starting in '{}'",
            self.scene_manager.room_count(),
            self.scene_manager.current_room_id().unwrap_or("none"),
        );

        // Create menu overlay and panel textures from menu_theme colors
        if let Some(ref ctx) = self.project_ctx {
            let theme = ctx.menu_theme();
            let bg = theme.bg_color;
            let panel = theme.panel_color;
            let bg_data = make_solid_texture(
                1, 1,
                (bg[0] * 255.0) as u8, (bg[1] * 255.0) as u8,
                (bg[2] * 255.0) as u8, (bg[3] * 255.0) as u8,
            );
            let panel_data = make_solid_texture(
                1, 1,
                (panel[0] * 255.0) as u8, (panel[1] * 255.0) as u8,
                (panel[2] * 255.0) as u8, (panel[3] * 255.0) as u8,
            );
            if let Some(renderer) = &mut self.renderer {
                self.menu_overlay_tex = renderer
                    .create_texture_rgba(&bg_data, 1, 1)
                    .expect("Failed to create menu overlay texture");
                self.menu_panel_tex = renderer
                    .create_texture_rgba(&panel_data, 1, 1)
                    .expect("Failed to create menu panel texture");
            }
        } else {
            // Fallback: use default theme colors
            let theme = MenuTheme::default();
            let bg = theme.bg_color;
            let panel = theme.panel_color;
            let bg_data = make_solid_texture(
                1, 1,
                (bg[0] * 255.0) as u8, (bg[1] * 255.0) as u8,
                (bg[2] * 255.0) as u8, (bg[3] * 255.0) as u8,
            );
            let panel_data = make_solid_texture(
                1, 1,
                (panel[0] * 255.0) as u8, (panel[1] * 255.0) as u8,
                (panel[2] * 255.0) as u8, (panel[3] * 255.0) as u8,
            );
            if let Some(renderer) = &mut self.renderer {
                self.menu_overlay_tex = renderer
                    .create_texture_rgba(&bg_data, 1, 1)
                    .expect("Failed to create menu overlay texture");
                self.menu_panel_tex = renderer
                    .create_texture_rgba(&panel_data, 1, 1)
                    .expect("Failed to create menu panel texture");
            }
        }

        // Initialize Python scripting runtime
        if let Some(ref ctx) = self.project_ctx {
            let scripts_dir = ctx.scripts_dir();
            if scripts_dir.is_dir() {
                match PyO3Runtime::new() {
                    Ok(mut runtime) => {
                        let scripts = discover_scripts(&scripts_dir);
                        for script_path in &scripts {
                            match runtime.load_script(script_path) {
                                Ok(()) => log::info!("Loaded script: {}", script_path.display()),
                                Err(e) => log::warn!("Failed to load script {}: {e}", script_path.display()),
                            }
                        }
                        // Load plugin scripts into the runtime
                        for script_path in self.plugin_registry.script_paths() {
                            if script_path.is_file() {
                                match runtime.load_script(&script_path) {
                                    Ok(()) => log::info!("Loaded plugin script: {}", script_path.display()),
                                    Err(e) => log::warn!("Failed to load plugin script {}: {e}", script_path.display()),
                                }
                            }
                        }

                        log::info!("Python scripting initialized ({} scripts, {} handlers)",
                            scripts.len(), runtime.registered_handlers().len());
                        self.script_runtime = Some(Box::new(runtime));
                    }
                    Err(e) => log::warn!("Failed to initialize Python runtime: {e}"),
                }
            }
        }

        // Start file watcher for hot reload
        if let Some(ref ctx) = self.project_ctx {
            let rooms = ctx.rooms_dir();
            let dialogs = ctx.dialogs_dir();
            let items = ctx.items_dir();
            let scripts = ctx.scripts_dir();
            let mut watch_dirs: Vec<&std::path::Path> = vec![&rooms, &dialogs, &items];
            if scripts.is_dir() {
                watch_dirs.push(&scripts);
            }
            match FileWatcher::new(&watch_dirs) {
                Ok(w) => {
                    log::info!("File watcher started for hot reload");
                    self.watcher = Some(w);
                }
                Err(e) => {
                    log::warn!("File watcher failed to start, hot reload disabled: {e}");
                }
            }
        }

        // AI thread setup
        if let Some(ref ctx) = self.project_ctx {
            let ai_cfg = ctx.ai_config();
            self.ai_timeout_secs = ai_cfg.timeout_secs;
            self.ai_max_tokens = ai_cfg.max_tokens;
            self.ai_config_enabled = ai_cfg.enabled;

            if ai_cfg.enabled {
                let api_key = std::env::var(&ai_cfg.api_key_env).ok();
                if api_key.is_none() {
                    log::warn!(
                        "AI enabled but env var '{}' not set -- AI nodes will use fallback text",
                        ai_cfg.api_key_env
                    );
                    self.ai_config_enabled = false;
                } else {
                    let base_url = ai_cfg.base_url.clone();
                    let model = ai_cfg.model.clone();
                    let timeout_secs = ai_cfg.timeout_secs;

                    let (req_tx, req_rx) = mpsc::channel::<AIGenerationRequest>();
                    let (resp_tx, resp_rx) = mpsc::channel::<AIGenerationResponse>();

                    self.ai_request_tx = Some(req_tx);
                    self.ai_response_rx = Some(resp_rx);

                    std::thread::spawn(move || {
                        let backend = HttpBackend::new(base_url, api_key, model, timeout_secs);
                        while let Ok(request) = req_rx.recv() {
                            let result = generate_response(
                                &request.context,
                                &backend,
                                request.max_tokens,
                            );
                            let _ = resp_tx.send(AIGenerationResponse {
                                node_id: request.node_id,
                                result,
                            });
                        }
                        log::info!("AI worker thread exiting");
                    });

                    log::info!("AI dialog worker thread started");
                }
            }
        }

        // Voice synthesis thread setup
        if let Some(ref ctx) = self.project_ctx {
            let voice_cfg = ctx.voice_config().clone();
            if voice_cfg.enabled {
                let (req_tx, req_rx) = mpsc::channel::<VoiceSynthRequest>();
                let (resp_tx, resp_rx) = mpsc::channel::<VoiceSynthResponse>();

                self.voice_request_tx = Some(req_tx);
                self.voice_response_rx = Some(resp_rx);

                // Determine primary backend
                let api_key = std::env::var(&voice_cfg.api_tts.api_key_env).ok();
                let primary_base_url = voice_cfg.api_tts.base_url.clone();
                let primary_model = voice_cfg.api_tts.model.clone();

                std::thread::spawn(move || {
                    // Primary: HTTP API backend (Kokoro local requires `kokoro` feature + model)
                    let primary: Box<dyn TTSBackend> = Box::new(
                        virelai_voice::http_tts::HttpTTSBackend::new(
                            virelai_voice::http_tts::TTSProvider::OpenAI,
                            primary_base_url,
                            api_key,
                            primary_model,
                            30,
                        ),
                    );

                    // No fallback configured by default; fallback chain handled here
                    let fallback: Option<Box<dyn TTSBackend>> = None;

                    while let Ok(request) = req_rx.recv() {
                        let tts_req = TTSRequest {
                            text: request.text,
                            voice_id: request.voice_id,
                            speed: request.speed,
                            pitch: request.pitch,
                            format: request.format,
                        };
                        let result = primary.synthesize(&tts_req)
                            .or_else(|e| {
                                log::warn!("Primary TTS failed: {e}, trying fallback...");
                                if let Some(ref fb) = fallback {
                                    fb.synthesize(&tts_req)
                                } else {
                                    Err(e)
                                }
                            });
                        let _ = resp_tx.send(VoiceSynthResponse {
                            node_id: request.node_id,
                            result,
                        });
                    }
                    log::info!("Voice synthesis worker thread exiting");
                });

                log::info!("Voice synthesis worker thread started");
            }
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
                // -- Timing --
                let now = Instant::now();
                let dt = now.duration_since(self.last_time).as_secs_f32().min(0.1);
                self.last_time = now;

                // Update perf stats (draw_calls from last frame, texture_count current)
                if let Some(renderer) = &self.renderer {
                    let draw_calls = renderer.draw_call_count() as u32;
                    let texture_count = renderer.texture_count() as u32;
                    self.perf_stats.update(dt, draw_calls, texture_count);
                }

                // -- Splash screen --
                if self.mode == InteractionMode::Splash {
                    self.splash_timer += dt;
                    if self.splash_timer >= SPLASH_DURATION {
                        self.mode = InteractionMode::Explore;
                    }
                    // Render splash: black background with teal "VIRELAI" text centered
                    if let (Some(renderer), Some(_)) = (&mut self.renderer, &self.bitmap_font) {
                        renderer.set_clear_color(Color::VIRELAI_BG);
                        let font = self.bitmap_font.as_ref().unwrap();
                        let viewport = self.camera.viewport_size();
                        let title = "V I R E L A I";
                        let scale = 4.0;
                        let (tw, th) = font.measure_text(title, scale);
                        let x = (viewport.x - tw) / 2.0;
                        let y = (viewport.y - th) / 2.0;
                        font.draw_text(renderer, title, Vector2::new(x, y), Color::VIRELAI_TEAL, scale, 0.0, 0.0);

                        let subtitle = "Adventure Game Engine";
                        let sub_scale = 2.0;
                        let (sw, _) = font.measure_text(subtitle, sub_scale);
                        let sx = (viewport.x - sw) / 2.0;
                        let sy = y + th + 20.0;
                        font.draw_text(renderer, subtitle, Vector2::new(sx, sy), Color::WHITE, sub_scale, 1.0, 0.0);

                        if let Err(e) = renderer.render(&self.camera) {
                            log::error!("Splash render error: {e}");
                        }
                    }
                    self.input.end_frame();
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                    return;
                }

                // -- Hot reload polling --
                if let Some(ref mut watcher) = self.watcher {
                    let changes = watcher.poll();
                    for change in changes {
                        if change.change_type == virelai_asset::watcher::ChangeType::Removed {
                            continue;
                        }
                        let path = &change.path;
                        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

                        if let Some(ref ctx) = self.project_ctx {
                            let is_room = path.starts_with(ctx.rooms_dir()) && ext == "ron";
                            let is_dialog = path.starts_with(ctx.dialogs_dir()) && ext == "toml";
                            let is_item = path.starts_with(ctx.items_dir()) && ext == "toml";

                            if is_room {
                                match self.scene_manager.load_room_from_file(path) {
                                    Ok(id) => {
                                        log::info!("Hot reloaded room: {id}");
                                        self.event_bus.emit(EngineEvent::AssetReloaded {
                                            path: path.to_string_lossy().to_string(),
                                            asset_type: virelai_core::events::ReloadedAssetType::Room,
                                        });
                                        if self.scene_manager.current_room_id() == Some(&id) {
                                            self.setup_room();
                                        }
                                    }
                                    Err(e) => log::warn!("Hot reload failed for {}: {e}", path.display()),
                                }
                            } else if is_dialog {
                                match self.dialog_engine.load_file(path) {
                                    Ok(id) => {
                                        log::info!("Hot reloaded dialog: {id}");
                                        self.event_bus.emit(EngineEvent::AssetReloaded {
                                            path: path.to_string_lossy().to_string(),
                                            asset_type: virelai_core::events::ReloadedAssetType::Dialog,
                                        });
                                    }
                                    Err(e) => log::warn!("Hot reload failed for {}: {e}", path.display()),
                                }
                            } else if is_item {
                                match self.item_registry.load_file(path) {
                                    Ok(id) => {
                                        log::info!("Hot reloaded item: {id}");
                                        self.event_bus.emit(EngineEvent::AssetReloaded {
                                            path: path.to_string_lossy().to_string(),
                                            asset_type: virelai_core::events::ReloadedAssetType::Item,
                                        });
                                    }
                                    Err(e) => log::warn!("Hot reload failed for {}: {e}", path.display()),
                                }
                            } else if ext == "py" {
                                if let Some(runtime) = &mut self.script_runtime {
                                    match runtime.reload_script(path) {
                                        Ok(()) => {
                                            log::info!("Hot reloaded script: {}", path.display());
                                            self.event_bus.emit(EngineEvent::AssetReloaded {
                                                path: path.to_string_lossy().to_string(),
                                                asset_type: virelai_core::events::ReloadedAssetType::Script,
                                            });
                                        }
                                        Err(e) => log::warn!("Failed to reload script: {e}"),
                                    }
                                }
                            }
                        }
                    }
                }

                // -- Debug overlay / console toggle (Backquote key) --
                if self.input.is_key_pressed(KeyCode::Backquote) && !self.debug_console.is_open() {
                    if !self.debug_overlay.enabled {
                        self.debug_overlay.enabled = true;
                        log::info!("Debug overlay enabled");
                    } else {
                        // Overlay already on -> open console
                        self.debug_console.set_open(true);
                        log::info!("Debug console opened");
                    }
                }

                // Console captures all keyboard input when open
                if self.debug_console.is_open() {
                    // Backquote or Escape closes console
                    if self.input.is_key_pressed(KeyCode::Backquote) || self.input.is_key_pressed(KeyCode::Escape) {
                        self.debug_console.set_open(false);
                        self.debug_overlay.enabled = false;
                        log::info!("Debug console and overlay closed");
                    }
                    // Enter executes command
                    else if self.input.is_key_pressed(KeyCode::Enter) {
                        let input = self.debug_console.take_input();
                        if !input.trim().is_empty() {
                            self.debug_console.push_output(&format!("> {}", input));
                            let ctx = self.build_console_context();
                            let (output, action) = execute_command(&input, &ctx);
                            if input.trim() == "clear" {
                                self.debug_console.clear_output();
                            } else {
                                self.debug_console.push_output_lines(&output);
                            }
                            self.apply_console_action(action);
                        }
                    }
                    // Backspace
                    else if self.input.is_key_pressed(KeyCode::Backspace) {
                        self.debug_console.backspace();
                    }
                    // History navigation
                    else if self.input.is_key_pressed(KeyCode::ArrowUp) {
                        self.debug_console.history_up();
                    }
                    else if self.input.is_key_pressed(KeyCode::ArrowDown) {
                        self.debug_console.history_down();
                    }
                    // Tab completion
                    else if self.input.is_key_pressed(KeyCode::Tab) {
                        let candidates = self.build_completion_candidates();
                        self.debug_console.tab_complete(&candidates);
                    }
                    // Character input: map held keys to ASCII characters
                    else {
                        // Map letter keys (A-Z)
                        for key in [
                            KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyC, KeyCode::KeyD,
                            KeyCode::KeyE, KeyCode::KeyF, KeyCode::KeyG, KeyCode::KeyH,
                            KeyCode::KeyI, KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL,
                            KeyCode::KeyM, KeyCode::KeyN, KeyCode::KeyO, KeyCode::KeyP,
                            KeyCode::KeyQ, KeyCode::KeyR, KeyCode::KeyS, KeyCode::KeyT,
                            KeyCode::KeyU, KeyCode::KeyV, KeyCode::KeyW, KeyCode::KeyX,
                            KeyCode::KeyY, KeyCode::KeyZ,
                        ] {
                            if self.input.is_key_pressed(key) {
                                if let Some(c) = debug_key_to_char(key) {
                                    self.debug_console.push_char(c);
                                }
                            }
                        }
                        // Map digit keys (0-9)
                        for key in [
                            KeyCode::Digit0, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3,
                            KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7,
                            KeyCode::Digit8, KeyCode::Digit9,
                        ] {
                            if self.input.is_key_pressed(key) {
                                if let Some(c) = debug_key_to_char(key) {
                                    self.debug_console.push_char(c);
                                }
                            }
                        }
                        // Space
                        if self.input.is_key_pressed(KeyCode::Space) {
                            self.debug_console.push_char(' ');
                        }
                    }

                    // Update cursor blink
                    self.debug_console.update_cursor(dt);
                }

                let screen_mouse = self.input.mouse_position();
                let cam_pos = self.camera.position();
                let world_mouse =
                    Vector2::new(screen_mouse.x + cam_pos.x, screen_mouse.y + cam_pos.y);

                // Skip normal game input when console is open
                if !self.debug_console.is_open() {

                // -- Escape handling --
                if self.input.is_key_pressed(KeyCode::Escape) {
                    match self.mode {
                        InteractionMode::OptionsMenu => {
                            // Close menu, save settings
                            self.mode = InteractionMode::Explore;
                            if let (Some(ref ctx), Some(ref resolved)) =
                                (&self.project_ctx, &self.resolved_settings)
                            {
                                let settings = resolved.to_player_settings();
                                let path = ctx.saves_dir().join("settings.toml");
                                if let Err(e) = settings.save_to_file(&path) {
                                    log::warn!("Failed to save settings: {e}");
                                }
                            }
                        }
                        InteractionMode::Explore => {
                            // Open options menu instead of quitting
                            self.mode = InteractionMode::OptionsMenu;
                            self.options_tab = 0;
                        }
                        _ => {
                            // Close any other overlay
                            self.mode = InteractionMode::Explore;
                            self.active_text_box = None;
                            self.verb_state.coin_visible = false;
                            self.inv_selected_slot = None;
                        }
                    }
                }

                // -- F5 Quick Save --
                if self.input.is_key_pressed(KeyCode::F5) && self.mode == InteractionMode::Explore {
                    self.perform_save(0);
                }

                // -- F9 Quick Load --
                if self.input.is_key_pressed(KeyCode::F9) && self.mode == InteractionMode::Explore {
                    self.perform_load(0);
                }

                // -- Tab toggles inventory --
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

                // -- Input handling by mode --
                match self.mode {
                    InteractionMode::Splash => {} // handled above with early return
                    InteractionMode::Explore => {
                        // Left click
                        if self.input.is_mouse_pressed(MouseButton::Left) {
                            // Check verb bar first
                            if let Some(action) = self.verb_bar_click(screen_mouse) {
                                match action {
                                    VerbBarAction::SetVerb(verb) => {
                                        self.verb_state.active_verb = verb;
                                        self.selected_item = None;
                                        self.event_bus
                                            .emit(EngineEvent::VerbChanged { verb });
                                    }
                                    VerbBarAction::ToggleInventory => {
                                        self.mode = InteractionMode::InventoryPanel;
                                        self.inv_selected_slot = None;
                                    }
                                }
                            } else if screen_mouse.y < VERB_BAR_Y {
                                // Click in world area
                                let clicked_hotspot = self
                                    .visible_hotspot_at(world_mouse)
                                    .filter(|hs| self.is_hotspot_interactable(hs))
                                    .map(|hs| (hs.walk_to, hs.id.clone()));

                                if let Some((walk_to, hotspot_id)) = clicked_hotspot {
                                    let target = walk_to.unwrap_or(world_mouse);
                                    let player_center = Vector2::new(
                                        self.player_pos.x + SPRITE_SIZE / 2.0,
                                        self.player_pos.y + SPRITE_SIZE / 2.0,
                                    );
                                    if let Some(grid) = &self.walk_grid {
                                        if let Some(path) =
                                            grid.find_path(player_center, target)
                                        {
                                            self.path_follower = Some(PathFollower::new(
                                                path,
                                                PLAYER_SPEED,
                                            ));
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
                                        if let Some(path) =
                                            grid.find_path(player_center, world_mouse)
                                        {
                                            self.path_follower = Some(PathFollower::new(
                                                path,
                                                PLAYER_SPEED,
                                            ));
                                        }
                                    }
                                    self.pending_action = None;
                                }
                            }
                        }

                        // Right click -- open verb coin
                        if self.input.is_mouse_pressed(MouseButton::Right)
                            && screen_mouse.y < VERB_BAR_Y
                        {
                            self.verb_state.coin_visible = true;
                            self.verb_state.coin_position = screen_mouse;
                            self.mode = InteractionMode::VerbCoin;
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
                        // Poll AI response
                        if self.waiting_for_ai {
                            // Check for timeout
                            if let Some(start) = self.ai_wait_start {
                                if start.elapsed().as_secs() >= self.ai_timeout_secs as u64 {
                                    log::warn!("AI generation timed out");
                                    self.handle_ai_failure("timeout");
                                }
                            }

                            // Check for response (non-blocking)
                            if self.waiting_for_ai {
                                let response = self.ai_response_rx
                                    .as_ref()
                                    .and_then(|rx| rx.try_recv().ok());
                                if let Some(response) = response {
                                    match response.result {
                                        Ok(text) => {
                                            self.handle_ai_success(&text);
                                        }
                                        Err(err) => {
                                            log::warn!("AI generation failed: {}", err);
                                            self.handle_ai_failure(&err.to_string());
                                        }
                                    }
                                }
                            }

                            // Update thinking animation (cycle dots)
                            if self.waiting_for_ai {
                                if let Some(start) = self.ai_wait_start {
                                    let elapsed = start.elapsed().as_millis();
                                    let dots = match (elapsed / 500) % 3 {
                                        0 => ".",
                                        1 => "..",
                                        _ => "...",
                                    };
                                    let tb = TextBox::new(
                                        Rect::new(140.0, 480.0, 1000.0, 140.0),
                                        dots,
                                        FONT_SCALE,
                                    );
                                    self.active_text_box = Some(tb);
                                }
                            }
                        }

                        // Poll voice synthesis response (non-blocking)
                        if self.voice_waiting {
                            let response = self.voice_response_rx
                                .as_ref()
                                .and_then(|rx| rx.try_recv().ok());
                            if let Some(response) = response {
                                self.voice_waiting = false;
                                match response.result {
                                    Ok(tts_result) => {
                                        // Play the synthesized audio
                                        if let Some(ref mut ae) = self.audio_engine {
                                            if let Err(e) = ae.play_voice_audio(
                                                &tts_result.audio_data,
                                                tts_result.sample_rate,
                                            ) {
                                                log::warn!("Failed to play TTS audio: {e}");
                                            }
                                        }
                                        self.current_visemes = tts_result.visemes;
                                        self.voice_playback_start = Some(Instant::now());
                                        self.event_bus.emit(EngineEvent::VoiceSynthCompleted {
                                            node_id: response.node_id,
                                        });
                                    }
                                    Err(e) => {
                                        log::warn!("Voice synthesis failed: {e}");
                                        self.event_bus.emit(EngineEvent::VoiceSynthFailed {
                                            node_id: response.node_id,
                                            reason: e.to_string(),
                                        });
                                    }
                                }
                            }
                        }

                        if self.input.is_mouse_pressed(MouseButton::Left) && !self.waiting_for_ai {
                            self.handle_dialog_click(screen_mouse);
                        }
                    }

                    InteractionMode::ShowText => {
                        if self.input.is_mouse_pressed(MouseButton::Left) {
                            self.active_text_box = None;
                            self.mode = InteractionMode::Explore;
                        }
                    }

                    #[allow(clippy::manual_range_contains)]
                    InteractionMode::OptionsMenu => {
                        // Options menu click handling
                        if self.input.is_mouse_pressed(MouseButton::Left) {
                            let mx = screen_mouse.x;
                            let my = screen_mouse.y;

                            // Tab clicks
                            if my >= MENU_TAB_Y && my < MENU_TAB_Y + MENU_TAB_HEIGHT {
                                let tab_width = 120.0;
                                for i in 0..3 {
                                    let tx = MENU_PANEL_X + 20.0 + i as f32 * tab_width;
                                    if mx >= tx && mx < tx + tab_width {
                                        self.options_tab = i as usize;
                                    }
                                }
                            }

                            // Quit button
                            let quit_y = MENU_PANEL_Y + MENU_PANEL_H - 50.0;
                            if my >= quit_y
                                && my < quit_y + 30.0
                                && mx >= MENU_LABEL_X
                                && mx < MENU_LABEL_X + 200.0
                            {
                                self.event_bus.emit(EngineEvent::Shutdown);
                                self.should_quit = true;
                            }

                            // Display tab: Resolution cycle, Fullscreen toggle
                            if self.options_tab == 0 {
                                let res_y = MENU_CONTENT_Y;
                                if my >= res_y && my < res_y + MENU_ROW_HEIGHT {
                                    if let Some(ref mut resolved) = self.resolved_settings {
                                        let current =
                                            (resolved.display_width(), resolved.display_height());
                                        let idx = COMMON_RESOLUTIONS
                                            .iter()
                                            .position(|r| *r == current)
                                            .unwrap_or(0);
                                        let new_idx = if mx < MENU_VALUE_X + 30.0 {
                                            if idx == 0 {
                                                COMMON_RESOLUTIONS.len() - 1
                                            } else {
                                                idx - 1
                                            }
                                        } else {
                                            (idx + 1) % COMMON_RESOLUTIONS.len()
                                        };
                                        let (w, h) = COMMON_RESOLUTIONS[new_idx];
                                        resolved.set_display(w, h, resolved.fullscreen());
                                        if let Some(ref window) = self.window {
                                            let _ = window.request_inner_size(
                                                winit::dpi::LogicalSize::new(w, h),
                                            );
                                        }
                                    }
                                }
                                let fs_y = MENU_CONTENT_Y + MENU_ROW_HEIGHT;
                                if my >= fs_y && my < fs_y + MENU_ROW_HEIGHT {
                                    if let Some(ref mut resolved) = self.resolved_settings {
                                        let new_fs = !resolved.fullscreen();
                                        resolved.set_display(
                                            resolved.display_width(),
                                            resolved.display_height(),
                                            new_fs,
                                        );
                                        if let Some(ref window) = self.window {
                                            window.set_fullscreen(if new_fs {
                                                Some(winit::window::Fullscreen::Borderless(None))
                                            } else {
                                                None
                                            });
                                        }
                                    }
                                }

                                // Language cycle (row 2, only if >1 locale)
                                if let Some(ref ctx) = self.project_ctx {
                                    let supported = &ctx.localization_config().supported_locales;
                                    if supported.len() > 1 {
                                        let lang_y = MENU_CONTENT_Y + 2.0 * MENU_ROW_HEIGHT;
                                        if my >= lang_y && my < lang_y + MENU_ROW_HEIGHT {
                                            let current_locale = self.string_table.as_ref()
                                                .map(|t| t.locale().to_string())
                                                .unwrap_or_else(|| ctx.localization_config().default_locale.clone());
                                            let idx = supported.iter()
                                                .position(|l| *l == current_locale)
                                                .unwrap_or(0);
                                            let new_idx = (idx + 1) % supported.len();
                                            let new_locale = &supported[new_idx];

                                            // Reload string table
                                            self.string_table = StringTable::load(&ctx.locales_dir(), new_locale).ok();

                                            // Save locale preference
                                            let mut player_settings = PlayerSettings::load_from_file(
                                                &ctx.saves_dir().join("settings.toml"),
                                            );
                                            player_settings.locale = Some(new_locale.clone());
                                            let _ = player_settings.save_to_file(
                                                &ctx.saves_dir().join("settings.toml"),
                                            );
                                            log::info!("Language changed to: {new_locale}");
                                        }
                                    }
                                }
                            }

                            // Audio tab: Volume sliders
                            if self.options_tab == 1 {
                                let music_y = MENU_CONTENT_Y;
                                let sfx_y = MENU_CONTENT_Y + MENU_ROW_HEIGHT;
                                let voice_y = MENU_CONTENT_Y + 2.0 * MENU_ROW_HEIGHT;
                                if my >= music_y
                                    && my < music_y + MENU_ROW_HEIGHT
                                    && mx >= MENU_VALUE_X
                                    && mx < MENU_VALUE_X + 150.0
                                {
                                    if let Some(ref mut resolved) = self.resolved_settings {
                                        let ratio =
                                            ((mx - MENU_VALUE_X) / 150.0).clamp(0.0, 1.0);
                                        resolved.set_music_volume((ratio * 100.0) as u32);
                                    }
                                }
                                if my >= sfx_y
                                    && my < sfx_y + MENU_ROW_HEIGHT
                                    && mx >= MENU_VALUE_X
                                    && mx < MENU_VALUE_X + 150.0
                                {
                                    if let Some(ref mut resolved) = self.resolved_settings {
                                        let ratio =
                                            ((mx - MENU_VALUE_X) / 150.0).clamp(0.0, 1.0);
                                        resolved.set_sfx_volume((ratio * 100.0) as u32);
                                    }
                                }
                                if my >= voice_y
                                    && my < voice_y + MENU_ROW_HEIGHT
                                    && mx >= MENU_VALUE_X
                                    && mx < MENU_VALUE_X + 150.0
                                {
                                    if let Some(ref mut resolved) = self.resolved_settings {
                                        let ratio =
                                            ((mx - MENU_VALUE_X) / 150.0).clamp(0.0, 1.0);
                                        resolved.set_voice_volume((ratio * 100.0) as u32);
                                    }
                                    if let Some(ref mut ae) = self.audio_engine {
                                        let vol = self.resolved_settings.as_ref()
                                            .map(|r| r.voice_volume())
                                            .unwrap_or(100);
                                        ae.set_voice_volume(vol as f32 / 100.0);
                                    }
                                }
                            }

                            // Custom tab: toggle/slider/choice clicks
                            if self.options_tab == 2 {
                                if let Some(ref ctx) = self.project_ctx {
                                    let defs = ctx.custom_settings().to_vec();
                                    for (i, def) in defs.iter().enumerate() {
                                        let row_y =
                                            MENU_CONTENT_Y + i as f32 * MENU_ROW_HEIGHT;
                                        if my >= row_y && my < row_y + MENU_ROW_HEIGHT {
                                            if let Some(ref mut resolved) =
                                                self.resolved_settings
                                            {
                                                use virelai_project::settings::SettingValue;
                                                match def.setting_type.as_str() {
                                                    "toggle" => {
                                                        let current =
                                                            match resolved.get_custom(&def.id) {
                                                                Some(SettingValue::Bool(b)) => b,
                                                                _ => false,
                                                            };
                                                        resolved.set_custom(
                                                            &def.id,
                                                            SettingValue::Bool(!current),
                                                        );
                                                    }
                                                    "slider" => {
                                                        if mx >= MENU_VALUE_X
                                                            && mx < MENU_VALUE_X + 150.0
                                                        {
                                                            let min = def.min.unwrap_or(0);
                                                            let max = def.max.unwrap_or(10);
                                                            let ratio = ((mx - MENU_VALUE_X)
                                                                / 150.0)
                                                                .clamp(0.0, 1.0);
                                                            let val = min
                                                                + ((max - min) as f32 * ratio)
                                                                    as i32;
                                                            resolved.set_custom(
                                                                &def.id,
                                                                SettingValue::Int(val),
                                                            );
                                                        }
                                                    }
                                                    "choice" => {
                                                        let current =
                                                            match resolved.get_custom(&def.id) {
                                                                Some(SettingValue::Text(s)) => s,
                                                                _ => String::new(),
                                                            };
                                                        if !def.options.is_empty() {
                                                            let idx = def
                                                                .options
                                                                .iter()
                                                                .position(|o| *o == current)
                                                                .unwrap_or(0);
                                                            let new_idx =
                                                                (idx + 1) % def.options.len();
                                                            resolved.set_custom(
                                                                &def.id,
                                                                SettingValue::Text(
                                                                    def.options[new_idx].clone(),
                                                                ),
                                                            );
                                                        }
                                                    }
                                                    _ => {}
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                } // end if !self.debug_console.is_open()

                // -- Path following --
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

                // -- Animation --
                if moving {
                    self.anim_state.set_state("walk");
                } else {
                    self.anim_state.set_state("idle");
                }
                self.anim_state.update(dt);

                // -- Check exits --
                if self.mode == InteractionMode::Explore {
                    let player_center = Vector2::new(
                        self.player_pos.x + SPRITE_SIZE / 2.0,
                        self.player_pos.y + SPRITE_SIZE / 2.0,
                    );

                    let exit_hit = self.scene_manager.current_room().and_then(|room| {
                        room.exits.iter().find_map(|exit| {
                            let r = Rect::new(
                                exit.region.0,
                                exit.region.1,
                                exit.region.2,
                                exit.region.3,
                            );
                            if r.contains(player_center) {
                                Some((exit.target_room.clone(), exit.id.clone()))
                            } else {
                                None
                            }
                        })
                    });

                    if let Some((target_room, exit_id)) = exit_hit {
                        self.transition_to_room(&target_room, &exit_id);
                        // Auto-save on room transition (slot 99)
                        self.perform_save(99);
                    }
                }

                // -- Camera --
                let player_center = Vector2::new(
                    self.player_pos.x + SPRITE_SIZE / 2.0,
                    self.player_pos.y + SPRITE_SIZE / 2.0,
                );
                self.camera.follow(player_center, dt);

                // -- Dispatch events (per-event, interleaved with Python handlers) --
                let events = self.event_bus.dispatch_iter();
                for event in &events {
                    // Engine handlers first
                    self.event_bus.dispatch_to_handlers(event);

                    // Python handlers second
                    if let Some((event_name, event_data)) = event_to_data(event) {
                        let snapshot = self.build_engine_snapshot();
                        virelai_script::pyo3_runtime::set_snapshot(snapshot);

                        if let Some(runtime) = &mut self.script_runtime {
                            let actions = runtime.dispatch_event(&event_name, &event_data);
                            for action in actions {
                                self.apply_script_action(action);
                            }
                        }

                        virelai_script::pyo3_runtime::clear_snapshot();
                    }
                }

                // -- Pre-compute tooltip and selected-item text (before renderer borrow) --
                let tooltip_text: Option<String> =
                    if self.mode == InteractionMode::Explore {
                        self.visible_hotspot_at(world_mouse).map(|hs| {
                            if let Some(item_id) = &self.selected_item {
                                let item_name = self
                                    .item_registry
                                    .get(item_id)
                                    .map(|d| d.name.clone())
                                    .unwrap_or_else(|| "???".to_string());
                                format!(
                                    "{} {} on {}",
                                    self.verb_state.active_verb, item_name, hs.name
                                )
                            } else {
                                format!("{} {}", self.verb_state.active_verb, hs.name)
                            }
                        })
                    } else {
                        None
                    };

                let selected_item_name: Option<String> =
                    if self.mode == InteractionMode::Explore {
                        self.selected_item.as_ref().map(|item_id| {
                            self.item_registry
                                .get(item_id)
                                .map(|d| d.name.clone())
                                .unwrap_or_else(|| "???".to_string())
                        })
                    } else {
                        None
                    };

                // -- Draw --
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
                    if let Some(tt) = &tooltip_text {
                        if let Some(font) = &self.bitmap_font {
                            font.draw_text(
                                renderer,
                                tt,
                                Vector2::new(screen_mouse.x + 12.0, screen_mouse.y - 20.0),
                                Color::WHITE,
                                FONT_SCALE,
                                900.0,
                                0.0,
                            );
                        }
                    }

                    // Verb bar
                    if let Some(font) = &self.bitmap_font {
                        draw_verb_bar(renderer, font, &self.verb_state, self.ui_bar_tex, self.ui_highlight_tex);
                    }

                    // Verb coin
                    if self.mode == InteractionMode::VerbCoin {
                        if let Some(font) = &self.bitmap_font {
                            draw_verb_coin(renderer, font, &self.verb_state, self.ui_bar_tex);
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
                                self.ui_bar_tex,
                                self.ui_highlight_tex,
                            );
                        }
                    }

                    // Active text box (dialog or action text)
                    if let Some(tb) = &self.active_text_box {
                        if let Some(font) = &self.bitmap_font {
                            tb.render(renderer, font, self.dialog_bg_tex, 980.0);
                        }
                    }

                    // Options menu
                    if self.mode == InteractionMode::OptionsMenu {
                        if let Some(ref resolved) = &self.resolved_settings {
                            let default_theme = MenuTheme::default();
                            let default_l10n = virelai_project::config::LocalizationConfig::default();
                            let (custom_defs, theme, l10n_cfg) = match &self.project_ctx {
                                Some(ctx) => (ctx.custom_settings(), ctx.menu_theme(), ctx.localization_config()),
                                None => (&[] as &[_], &default_theme, &default_l10n),
                            };
                            let current_locale = self.string_table.as_ref()
                                .map(|t| t.locale())
                                .unwrap_or(&l10n_cfg.default_locale);
                            if let Some(font) = &self.bitmap_font {
                                draw_options_menu(
                                    renderer,
                                    font,
                                    self.ui_tex,
                                    self.menu_overlay_tex,
                                    self.menu_panel_tex,
                                    self.options_tab,
                                    resolved,
                                    custom_defs,
                                    theme,
                                    &l10n_cfg.supported_locales,
                                    current_locale,
                                );
                            }
                        }
                    }

                    // Cursor indicator
                    if self.mode == InteractionMode::Explore {
                        draw_cursor_indicator(
                            renderer,
                            &self.verb_state,
                            screen_mouse,
                            self.ui_tex,
                        );
                    }

                    // Selected item indicator near cursor
                    if let Some(name) = &selected_item_name {
                        if let Some(font) = &self.bitmap_font {
                            font.draw_text(
                                renderer,
                                name,
                                Vector2::new(screen_mouse.x + 12.0, screen_mouse.y + 8.0),
                                Color::WHITE,
                                1.5,
                                999.0,
                                0.0,
                            );
                        }
                    }

                    // -- Script draw commands (depth 890) --
                    for cmd in &self.script_draw_commands {
                        match cmd {
                            ScriptDrawCommand::Text { text, x, y, scale, .. } => {
                                if let Some(font) = &self.bitmap_font {
                                    font.draw_text(renderer, text, Vector2::new(*x, *y), Color::WHITE, *scale, 890.0, 0.0);
                                }
                            }
                            ScriptDrawCommand::Rect { x, y, w, h, .. } => {
                                renderer.draw(DrawCommand {
                                    texture_index: self.ui_tex,
                                    src_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
                                    position: Vector2::new(*x, *y),
                                    size: Vector2::new(*w, *h),
                                    depth: 890.0,
                                    scroll_factor: 0.0,
                                });
                            }
                        }
                    }

                    // -- Debug overlay rendering --
                    if self.debug_overlay.enabled {
                        if let Some(ref colors) = self.debug_color_textures {
                            if let Some(font) = &self.bitmap_font {
                                // Hotspot overlay
                                if self.debug_overlay.show_hotspots {
                                    let hotspot_data: Vec<(Rect, String, Option<Vector2>)> = self.hotspot_map
                                        .as_ref()
                                        .map(|hm| hm.iter().map(|hs| (hs.region, hs.id.clone(), hs.walk_to)).collect())
                                        .unwrap_or_default();
                                    draw_hotspot_overlay(
                                        renderer, font, &hotspot_data,
                                        colors.green, colors.yellow, 920.0,
                                    );
                                }

                                // Walk grid overlay
                                if self.debug_overlay.show_walkgrid {
                                    if let Some(ref grid) = self.walk_grid {
                                        let w = grid.width();
                                        let h = grid.height();
                                        let walkable_data: Vec<bool> = (0..h)
                                            .flat_map(|y| (0..w).map(move |x| (x, y)))
                                            .map(|(x, y)| grid.is_walkable(x, y))
                                            .collect();
                                        draw_walkgrid_overlay(
                                            renderer, w, h, grid.cell_size(), grid.origin(),
                                            &walkable_data, colors.blue, colors.red, 915.0,
                                        );
                                    }
                                }

                                // Walk area overlay
                                if self.debug_overlay.show_walkareas {
                                    if let Some(room) = self.scene_manager.current_room() {
                                        let wa_data: Vec<(String, Vec<(f32, f32)>)> = room.walk_areas.iter()
                                            .map(|wa| (wa.id.clone(), wa.polygon.clone()))
                                            .collect();
                                        draw_walkarea_overlay(renderer, font, &wa_data, colors.cyan, 925.0);
                                    }
                                }

                                // Exit overlay
                                if self.debug_overlay.show_exits {
                                    if let Some(room) = self.scene_manager.current_room() {
                                        let exit_data: Vec<(Rect, String)> = room.exits.iter()
                                            .map(|e| (
                                                Rect::new(e.region.0, e.region.1, e.region.2, e.region.3),
                                                e.target_room.clone(),
                                            ))
                                            .collect();
                                        draw_exit_overlay(renderer, font, &exit_data, colors.orange, 930.0);
                                    }
                                }

                                // Player info
                                if self.debug_overlay.show_player_info {
                                    draw_player_info(renderer, font, self.player_pos, 935.0);
                                }

                                // Perf stats (always screen-space)
                                if self.debug_overlay.show_perf {
                                    draw_perf_stats(
                                        renderer, font, &self.perf_stats,
                                        colors.dark_bg, 1280.0, 995.0,
                                    );
                                }
                            }
                        }
                    }

                    // Debug console rendering
                    if self.debug_console.is_open() {
                        if let Some(ref colors) = self.debug_color_textures {
                            if let Some(font) = &self.bitmap_font {
                                draw_console(
                                    renderer, font, &self.debug_console,
                                    colors.dark_bg, 1280.0, 720.0, 998.0,
                                );
                            }
                        }
                    }

                    // Render
                    if let Err(e) = renderer.render(&self.camera) {
                        log::error!("Render error: {e}");
                    }
                }

                // -- End frame --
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

/// Simple timestamp (no chrono dependency).
fn chrono_timestamp() -> String {
    format!(
        "{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    )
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
        WK::KeyE => KeyCode::KeyE,
        WK::KeyF => KeyCode::KeyF,
        WK::KeyG => KeyCode::KeyG,
        WK::KeyH => KeyCode::KeyH,
        WK::KeyI => KeyCode::KeyI,
        WK::KeyJ => KeyCode::KeyJ,
        WK::KeyK => KeyCode::KeyK,
        WK::KeyL => KeyCode::KeyL,
        WK::KeyM => KeyCode::KeyM,
        WK::KeyN => KeyCode::KeyN,
        WK::KeyO => KeyCode::KeyO,
        WK::KeyP => KeyCode::KeyP,
        WK::KeyQ => KeyCode::KeyQ,
        WK::KeyR => KeyCode::KeyR,
        WK::KeyS => KeyCode::KeyS,
        WK::KeyT => KeyCode::KeyT,
        WK::KeyU => KeyCode::KeyU,
        WK::KeyV => KeyCode::KeyV,
        WK::KeyW => KeyCode::KeyW,
        WK::KeyX => KeyCode::KeyX,
        WK::KeyY => KeyCode::KeyY,
        WK::KeyZ => KeyCode::KeyZ,
        WK::Digit0 => KeyCode::Digit0,
        WK::Digit1 => KeyCode::Digit1,
        WK::Digit2 => KeyCode::Digit2,
        WK::Digit3 => KeyCode::Digit3,
        WK::Digit4 => KeyCode::Digit4,
        WK::Digit5 => KeyCode::Digit5,
        WK::Digit6 => KeyCode::Digit6,
        WK::Digit7 => KeyCode::Digit7,
        WK::Digit8 => KeyCode::Digit8,
        WK::Digit9 => KeyCode::Digit9,
        WK::Backquote => KeyCode::Backquote,
        WK::Backspace => KeyCode::Backspace,
        WK::F1 => KeyCode::F1,
        WK::F5 => KeyCode::F5,
        WK::F9 => KeyCode::F9,
        _ => return None,
    })
}

/// Map a KeyCode to a lowercase ASCII character for debug console input.
fn debug_key_to_char(key: KeyCode) -> Option<char> {
    match key {
        KeyCode::KeyA => Some('a'), KeyCode::KeyB => Some('b'), KeyCode::KeyC => Some('c'),
        KeyCode::KeyD => Some('d'), KeyCode::KeyE => Some('e'), KeyCode::KeyF => Some('f'),
        KeyCode::KeyG => Some('g'), KeyCode::KeyH => Some('h'), KeyCode::KeyI => Some('i'),
        KeyCode::KeyJ => Some('j'), KeyCode::KeyK => Some('k'), KeyCode::KeyL => Some('l'),
        KeyCode::KeyM => Some('m'), KeyCode::KeyN => Some('n'), KeyCode::KeyO => Some('o'),
        KeyCode::KeyP => Some('p'), KeyCode::KeyQ => Some('q'), KeyCode::KeyR => Some('r'),
        KeyCode::KeyS => Some('s'), KeyCode::KeyT => Some('t'), KeyCode::KeyU => Some('u'),
        KeyCode::KeyV => Some('v'), KeyCode::KeyW => Some('w'), KeyCode::KeyX => Some('x'),
        KeyCode::KeyY => Some('y'), KeyCode::KeyZ => Some('z'),
        KeyCode::Digit0 => Some('0'), KeyCode::Digit1 => Some('1'), KeyCode::Digit2 => Some('2'),
        KeyCode::Digit3 => Some('3'), KeyCode::Digit4 => Some('4'), KeyCode::Digit5 => Some('5'),
        KeyCode::Digit6 => Some('6'), KeyCode::Digit7 => Some('7'), KeyCode::Digit8 => Some('8'),
        KeyCode::Digit9 => Some('9'),
        KeyCode::Space => Some(' '),
        _ => None,
    }
}

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info"),
    ).init();

    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Editor { project: _ }) => {
            println!("Run the editor with: cargo run -p virelai_editor_bin");
        }
        Some(Commands::Check { project, locale }) => {
            run_check(project, locale);
        }
        Some(Commands::Build { project, target, release }) => {
            run_build(project, &target, release);
        }
        Some(Commands::Pack { project }) => {
            run_pack(project);
        }
        Some(Commands::Run { project, release }) => {
            run_game(project, release);
        }
        Some(Commands::New { name, template: _ }) => {
            run_new(&name);
        }
        Some(Commands::Voice { action, project }) => {
            run_voice(&action, project);
        }
        None => {
            run_game(None, false);
        }
    }
}

fn run_new(name: &str) {
    use virelai_project::recent_projects::RecentProjectsList;

    let parent_dir = std::env::current_dir().unwrap();
    match virelai_project::scaffold::scaffold_project(name, &parent_dir) {
        Ok(path) => {
            let path_str = path.to_string_lossy().to_string();
            let mut recent = RecentProjectsList::load();
            recent.add(name, &path_str);
            if let Err(e) = recent.save() {
                log::warn!("Failed to save recent projects: {e}");
            }
            println!("Created project '{}' at {}", name, path_str);
        }
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
}

fn run_voice(action: &str, project_flag: Option<String>) {
    match action {
        "setup" => run_voice_setup(),
        "list" => run_voice_list(project_flag),
        "test" => run_voice_test(project_flag),
        _ => {
            eprintln!("Unknown voice action: '{action}'");
            eprintln!("Usage: virelai voice <action>");
            eprintln!("  setup  - Download Kokoro TTS model");
            eprintln!("  list   - List available voices");
            eprintln!("  test   - Synthesize and play a test phrase");
            std::process::exit(1);
        }
    }
}

fn run_voice_setup() {
    let model_dir = dirs::home_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join(".virelai")
        .join("models");

    let model_path = model_dir.join("kokoro-82m.onnx");

    if model_path.exists() {
        println!("Kokoro model already exists at: {}", model_path.display());
        return;
    }

    println!("Kokoro TTS model setup");
    println!("======================");
    println!();

    let url = "https://huggingface.co/hexgrad/Kokoro-82M/resolve/main/kokoro-v1.0.onnx";

    println!("Model URL: {url}");
    println!("Target:    {}", model_path.display());
    println!();

    // Create the directory
    if let Err(e) = std::fs::create_dir_all(&model_dir) {
        eprintln!("Failed to create model directory: {e}");
        std::process::exit(1);
    }

    println!("Downloading... (this may take a while, the model is ~150 MB)");

    match reqwest::blocking::get(url) {
        Ok(response) => {
            if !response.status().is_success() {
                eprintln!("Download failed: HTTP {}", response.status());
                eprintln!("You can manually download the model:");
                eprintln!("  curl -L -o \"{}\" \"{}\"", model_path.display(), url);
                std::process::exit(1);
            }
            match response.bytes() {
                Ok(bytes) => {
                    if let Err(e) = std::fs::write(&model_path, &bytes) {
                        eprintln!("Failed to write model file: {e}");
                        std::process::exit(1);
                    }
                    println!(
                        "Downloaded {} bytes to {}",
                        bytes.len(),
                        model_path.display()
                    );
                }
                Err(e) => {
                    eprintln!("Failed to read response body: {e}");
                    eprintln!("You can manually download the model:");
                    eprintln!("  curl -L -o \"{}\" \"{}\"", model_path.display(), url);
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("Download failed: {e}");
            eprintln!();
            eprintln!("You can manually download the model:");
            eprintln!("  curl -L -o \"{}\" \"{}\"", model_path.display(), url);
            std::process::exit(1);
        }
    }
}

fn run_voice_list(project_flag: Option<String>) {
    use virelai_voice::backend::TTSBackend;
    use virelai_voice::http_tts::{HttpTTSBackend, TTSProvider};

    // Try to load project config to determine backend
    let project_toml = project_flag
        .map(std::path::PathBuf::from)
        .or_else(|| discover_project_toml(&std::env::current_dir().unwrap_or_default()));

    let provider = if let Some(ref toml_path) = project_toml {
        match ProjectContext::load(toml_path) {
            Ok(ctx) => {
                println!(
                    "Project: {} v{}",
                    ctx.project_name(),
                    ctx.project_version()
                );
                // Check if project specifies a provider; default to kokoro voice list
                "kokoro".to_string()
            }
            Err(_) => "kokoro".to_string(),
        }
    } else {
        "kokoro".to_string()
    };

    println!();

    match provider.as_str() {
        "kokoro" => {
            // Show Kokoro voices (hardcoded list -- doesn't require model file)
            println!("Kokoro TTS voices (local):");
            println!("{:<20} {:<35} Language", "ID", "Name");
            println!("{}", "-".repeat(65));

            // Use the HttpTTSBackend as a quick way to show OpenAI voices too,
            // but for Kokoro we list directly from the known voice table.
            let kokoro_voices = [
                ("af_bella", "Bella (American Female)", "en-US"),
                ("af_nicole", "Nicole (American Female)", "en-US"),
                ("af_sarah", "Sarah (American Female)", "en-US"),
                ("af_sky", "Sky (American Female)", "en-US"),
                ("af_alloy", "Alloy (American Female)", "en-US"),
                ("af_aoede", "Aoede (American Female)", "en-US"),
                ("af_heart", "Heart (American Female)", "en-US"),
                ("af_jessica", "Jessica (American Female)", "en-US"),
                ("af_kore", "Kore (American Female)", "en-US"),
                ("af_nova", "Nova (American Female)", "en-US"),
                ("af_river", "River (American Female)", "en-US"),
                ("af_stella", "Stella (American Female)", "en-US"),
                ("am_adam", "Adam (American Male)", "en-US"),
                ("am_michael", "Michael (American Male)", "en-US"),
                ("am_echo", "Echo (American Male)", "en-US"),
                ("am_eric", "Eric (American Male)", "en-US"),
                ("am_fenrir", "Fenrir (American Male)", "en-US"),
                ("am_liam", "Liam (American Male)", "en-US"),
                ("am_onyx", "Onyx (American Male)", "en-US"),
                ("am_puck", "Puck (American Male)", "en-US"),
                ("bf_emma", "Emma (British Female)", "en-GB"),
                ("bf_isabella", "Isabella (British Female)", "en-GB"),
                ("bf_alice", "Alice (British Female)", "en-GB"),
                ("bf_lily", "Lily (British Female)", "en-GB"),
                ("bm_george", "George (British Male)", "en-GB"),
                ("bm_lewis", "Lewis (British Male)", "en-GB"),
            ];
            for (id, name, lang) in &kokoro_voices {
                println!("{:<20} {:<35} {}", id, name, lang);
            }
            println!();
            println!("{} voices available", kokoro_voices.len());

            // Also show API voices
            println!();
            println!("OpenAI TTS voices (API fallback):");
            let api_backend = HttpTTSBackend::new(
                TTSProvider::OpenAI,
                "https://api.openai.com/v1".to_string(),
                None,
                "tts-1".to_string(),
                30,
            );
            let api_voices = api_backend.available_voices();
            println!("{:<20} {:<35} Language", "ID", "Name");
            println!("{}", "-".repeat(65));
            for v in &api_voices {
                println!("{:<20} {:<35} {}", v.id, v.name, v.language);
            }
            println!();
            println!("{} voices available", api_voices.len());
        }
        _ => {
            println!("Unknown provider: {provider}");
        }
    }
}

fn run_voice_test(project_flag: Option<String>) {
    use virelai_voice::backend::TTSBackend;
    use virelai_voice::http_tts::{HttpTTSBackend, TTSProvider};
    use virelai_voice::voice_profile::{AudioFormat, TTSRequest};

    let _ = project_flag; // reserved for future use

    println!("Voice test: synthesizing speech...");
    println!();

    // Try Kokoro local model first
    let model_path = dirs::home_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join(".virelai")
        .join("models")
        .join("kokoro-82m.onnx");

    if model_path.exists() {
        println!("Using Kokoro local backend: {}", model_path.display());
        match virelai_voice::kokoro::KokoroBackend::new(&model_path) {
            Ok(backend) => {
                let request = TTSRequest {
                    text: "Hello, welcome to Virelai".to_string(),
                    voice_id: "af_bella".to_string(),
                    speed: 1.0,
                    pitch: 0.0,
                    format: AudioFormat::RawPcm,
                };
                match backend.synthesize(&request) {
                    Ok(result) => {
                        println!(
                            "Synthesized {} bytes of audio at {} Hz",
                            result.audio_data.len(),
                            result.sample_rate
                        );
                        // Play via AudioEngine
                        match AudioEngine::new() {
                            Ok(mut engine) => {
                                if let Err(e) = engine.play_voice_audio(
                                    &result.audio_data,
                                    result.sample_rate,
                                ) {
                                    eprintln!("Playback error: {e}");
                                } else {
                                    println!("Playing audio...");
                                    // Wait for playback to finish
                                    while engine.is_voice_playing() {
                                        std::thread::sleep(
                                            std::time::Duration::from_millis(100),
                                        );
                                    }
                                    println!("Done.");
                                }
                            }
                            Err(e) => eprintln!("Audio engine error: {e}"),
                        }
                        return;
                    }
                    Err(e) => {
                        println!("Kokoro synthesis failed: {e}");
                        println!("(This is expected if the inference pipeline is not yet complete)");
                    }
                }
            }
            Err(e) => {
                println!("Failed to load Kokoro model: {e}");
            }
        }
    } else {
        println!(
            "Kokoro model not found at: {}",
            model_path.display()
        );
        println!("Run 'virelai voice setup' to download it.");
    }

    // Fall back to API
    println!();
    println!("Attempting OpenAI API fallback...");
    let api_key = std::env::var("OPENAI_API_KEY").ok();
    if api_key.is_none() {
        println!("OPENAI_API_KEY not set. Cannot test API backend.");
        println!();
        println!("To test voice synthesis, either:");
        println!("  1. Run 'virelai voice setup' to download the local Kokoro model");
        println!("  2. Set OPENAI_API_KEY and run 'virelai voice test' again");
        return;
    }

    let backend = HttpTTSBackend::new(
        TTSProvider::OpenAI,
        "https://api.openai.com/v1".to_string(),
        api_key,
        "tts-1".to_string(),
        30,
    );

    let request = TTSRequest {
        text: "Hello, welcome to Virelai".to_string(),
        voice_id: "alloy".to_string(),
        speed: 1.0,
        pitch: 0.0,
        format: AudioFormat::RawPcm,
    };

    match backend.synthesize(&request) {
        Ok(result) => {
            println!(
                "Synthesized {} bytes of audio at {} Hz",
                result.audio_data.len(),
                result.sample_rate
            );
            match AudioEngine::new() {
                Ok(mut engine) => {
                    if let Err(e) =
                        engine.play_voice_audio(&result.audio_data, result.sample_rate)
                    {
                        eprintln!("Playback error: {e}");
                    } else {
                        println!("Playing audio...");
                        while engine.is_voice_playing() {
                            std::thread::sleep(std::time::Duration::from_millis(100));
                        }
                        println!("Done.");
                    }
                }
                Err(e) => eprintln!("Audio engine error: {e}"),
            }
        }
        Err(e) => {
            eprintln!("API synthesis failed: {e}");
        }
    }
}

fn run_game(project_flag: Option<String>, release: bool) {
    log::info!("Virelai Engine v{}", env!("CARGO_PKG_VERSION"));

    // Discover project.toml
    let project_toml = project_flag
        .map(std::path::PathBuf::from)
        .or_else(|| discover_project_toml(&std::env::current_dir().unwrap_or_default()));

    let (project_ctx, catalog, resolved_settings, compress_saves, plugin_registry, string_table) = if let Some(ref toml_path) =
        project_toml
    {
        match ProjectContext::load(toml_path) {
            Ok(ctx) => {
                log::info!("Loaded project: {} v{}", ctx.project_name(), ctx.project_version());

                // Scan asset catalog
                let scan_dirs = ScanDirs {
                    project_root: ctx.root().to_path_buf(),
                    rooms: ctx.rooms_dir(),
                    dialogs: ctx.dialogs_dir(),
                    items: ctx.items_dir(),
                    art: ctx.art_dir(),
                    audio: ctx.audio_dir(),
                    scripts: ctx.scripts_dir(),
                    plugins: ctx.plugins_dir(),
                    locales: ctx.locales_dir(),
                };
                let mut catalog = AssetCatalog::scan(&scan_dirs);
                log::info!("Asset catalog: {} entries", catalog.count());

                // Load plugins
                let (plugin_registry, plugin_errors) = if ctx.plugins_config().enabled {
                    PluginRegistry::load_all(
                        &ctx.plugins_dir(),
                        ctx.project_version(),
                        ctx.plugins_config().strict_versions,
                    )
                } else {
                    (PluginRegistry::new(), Vec::new())
                };

                for error in &plugin_errors {
                    log::warn!("Plugin error: {error}");
                }
                for plugin in plugin_registry.list() {
                    log::info!("Plugin loaded: {} v{}", plugin.manifest.name, plugin.manifest.version);
                }

                // Merge plugin data directories into catalog
                for (data_type, data_dir) in plugin_registry.data_dirs() {
                    if data_dir.is_dir() {
                        match data_type.as_str() {
                            "rooms" => AssetCatalog::scan_additional_dir(
                                &scan_dirs.project_root, &data_dir, "ron", AssetType::Room, &mut catalog,
                            ),
                            "dialogs" => AssetCatalog::scan_additional_dir(
                                &scan_dirs.project_root, &data_dir, "toml", AssetType::Dialog, &mut catalog,
                            ),
                            "items" => AssetCatalog::scan_additional_dir(
                                &scan_dirs.project_root, &data_dir, "toml", AssetType::Item, &mut catalog,
                            ),
                            _ => {}
                        }
                    }
                }

                // Load player settings
                let player_settings = PlayerSettings::load_from_file(&ctx.saves_dir().join("settings.toml"));

                // Determine active locale and load string table
                let active_locale = player_settings.locale.as_deref()
                    .unwrap_or(&ctx.localization_config().default_locale);
                let string_table = if ctx.locales_dir().is_dir() {
                    match StringTable::load(&ctx.locales_dir(), active_locale) {
                        Ok(table) => {
                            log::info!("Loaded {} locale: {} entries", table.locale(), table.len());
                            Some(table)
                        }
                        Err(e) => {
                            log::warn!("Failed to load locale '{}': {e}", active_locale);
                            None
                        }
                    }
                } else {
                    None
                };

                // Merge settings
                let resolved = ResolvedSettings::merge(
                    ctx.display_config(),
                    ctx.audio_config(),
                    &player_settings,
                    ctx.custom_settings(),
                );

                let compress = ctx.build_config().compress_saves || release;

                (Some(ctx), Some(catalog), Some(resolved), compress, plugin_registry, string_table)
            }
            Err(e) => {
                log::warn!("Failed to load project.toml: {e}");
                (None, None, None, false, PluginRegistry::new(), None)
            }
        }
    } else {
        log::warn!("No project.toml found, using fallback test data paths");
        // Provide default resolved settings so the options menu works even in fallback mode
        let resolved = ResolvedSettings::merge(
            &virelai_project::config::DisplayConfig::default(),
            &virelai_project::config::AudioConfig::default(),
            &PlayerSettings::default(),
            &[],
        );
        (None, None, Some(resolved), false, PluginRegistry::new(), None)
    };

    // Check for game.vpak next to the binary (distributable builds)
    let vpak_reader = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .and_then(|dir| {
            let vpak_path = dir.join("game.vpak");
            if vpak_path.is_file() {
                match VpakReader::open(&vpak_path) {
                    Ok(reader) => {
                        log::info!("Loaded game.vpak with {} entries", reader.list_entries().len());
                        Some(reader)
                    }
                    Err(e) => {
                        log::error!("Failed to open game.vpak: {e}");
                        None
                    }
                }
            } else {
                None
            }
        });

    let event_loop = window::create_event_loop().expect("Failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App::new(project_ctx, catalog, resolved_settings, compress_saves, plugin_registry, string_table);
    app.vpak_reader = vpak_reader;
    event_loop.run_app(&mut app).expect("Event loop error");
    log::info!("Virelai Engine shut down cleanly");
}

fn run_check(project_path: Option<String>, locale: Option<String>) {
    use std::collections::HashSet;
    use virelai_asset::validation::{validate, Severity};

    // Find and load project
    let project_toml = project_path
        .map(std::path::PathBuf::from)
        .or_else(|| discover_project_toml(&std::env::current_dir().unwrap_or_default()));

    let toml_path = match project_toml {
        Some(p) => p,
        None => {
            eprintln!("Error: No project.toml found");
            std::process::exit(1);
        }
    };

    let ctx = match ProjectContext::load(&toml_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };

    println!(
        "Virelai check: {} v{}",
        ctx.project_name(),
        ctx.project_version()
    );

    // Scan catalog
    let scan_dirs = ScanDirs {
        project_root: ctx.root().to_path_buf(),
        rooms: ctx.rooms_dir(),
        dialogs: ctx.dialogs_dir(),
        items: ctx.items_dir(),
        art: ctx.art_dir(),
        audio: ctx.audio_dir(),
        scripts: ctx.scripts_dir(),
        plugins: ctx.plugins_dir(),
        locales: ctx.locales_dir(),
    };
    let catalog = AssetCatalog::scan(&scan_dirs);

    let rooms = catalog.list(AssetType::Room);
    let dialogs = catalog.list(AssetType::Dialog);
    let items = catalog.list(AssetType::Item);
    let textures = catalog.list(AssetType::Texture);
    let audio = catalog.list(AssetType::Audio);

    println!(
        "Assets: {} rooms, {} dialogs, {} items, {} textures, {} audio",
        rooms.len(),
        dialogs.len(),
        items.len(),
        textures.len(),
        audio.len()
    );

    // Load all data to extract IDs and references
    let mut scene_manager = SceneManager::new();
    let mut dialog_engine = DialogEngine::new();
    let mut item_registry = ItemRegistry::new();

    let mut known_rooms = HashSet::new();
    let mut known_dialogs = HashSet::new();
    let mut known_items = HashSet::new();
    let mut known_hotspots = HashSet::new();
    let mut exit_targets = Vec::new();
    let mut dialog_refs = Vec::new();
    let mut pickup_refs = Vec::new();
    let mut use_on_refs = Vec::new();

    for entry in &rooms {
        match scene_manager.load_room_from_file(&entry.path) {
            Ok(id) => {
                if let Some(room) = scene_manager.room(&id) {
                    for exit in &room.exits {
                        exit_targets.push((id.clone(), exit.target_room.clone()));
                    }
                    for hotspot in &room.hotspots {
                        known_hotspots.insert(hotspot.id.clone());
                        if let Some(ref dialog_ref) = hotspot.dialog_ref {
                            dialog_refs.push((id.clone(), dialog_ref.clone()));
                        }
                        if let Some(ref pickup_item) = hotspot.pickup_item {
                            pickup_refs.push((id.clone(), pickup_item.clone()));
                        }
                    }
                }
                known_rooms.insert(id);
            }
            Err(e) => eprintln!("  Failed to load room {}: {e}", entry.relative_path),
        }
    }

    for entry in &dialogs {
        match dialog_engine.load_file(&entry.path) {
            Ok(id) => {
                known_dialogs.insert(id);
            }
            Err(e) => eprintln!("  Failed to load dialog {}: {e}", entry.relative_path),
        }
    }

    for entry in &items {
        match item_registry.load_file(&entry.path) {
            Ok(id) => {
                for use_on in item_registry.use_on_entries(&id) {
                    use_on_refs.push((id.clone(), use_on.hotspot.clone()));
                }
                known_items.insert(id);
            }
            Err(e) => eprintln!("  Failed to load item {}: {e}", entry.relative_path),
        }
    }

    // Collect all cataloged asset file paths for existence checking
    let asset_files: Vec<(String, std::path::PathBuf)> = catalog
        .list(AssetType::Texture)
        .iter()
        .chain(catalog.list(AssetType::Audio).iter())
        .map(|e| (e.relative_path.clone(), e.path.clone()))
        .collect();

    // Run validation
    let errors = validate(
        &known_rooms,
        &known_dialogs,
        &known_items,
        &exit_targets,
        &dialog_refs,
        &pickup_refs,
        &use_on_refs,
        &known_hotspots,
        &asset_files,
    );

    let error_count = errors.iter().filter(|e| e.severity == Severity::Error).count();
    let warning_count = errors
        .iter()
        .filter(|e| e.severity == Severity::Warning)
        .count();

    if errors.is_empty() {
        println!("All references valid");
    } else {
        for err in &errors {
            let prefix = match err.severity {
                Severity::Error => "ERROR",
                Severity::Warning => "WARN ",
            };
            println!("  {} [{}] {}", prefix, err.source_file, err.message);
        }
    }

    // ── Locale validation ─────────────────────────────────────────────────────
    let mut missing_translations = 0usize;
    if let Some(ref target_locale) = locale {
        let locales_dir = ctx.locales_dir();
        if !locales_dir.is_dir() {
            eprintln!("Error: locales directory not found at {}", locales_dir.display());
            std::process::exit(1);
        }

        let default_locale = ctx.localization_config().default_locale.clone();

        // Load default locale table
        let default_table = match StringTable::load(&locales_dir, &default_locale) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Error: failed to load default locale '{default_locale}': {e}");
                std::process::exit(1);
            }
        };

        // Load target locale table
        let target_table = match StringTable::load(&locales_dir, target_locale) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Error: failed to load locale '{target_locale}': {e}");
                std::process::exit(1);
            }
        };

        println!("\nLocale check: {target_locale} vs {default_locale} (default)");
        println!("Keys in {default_locale}: {}", default_table.len());
        println!("Keys in {target_locale}: {}", target_table.len());

        // Find missing keys (in default but not in target)
        let mut missing: Vec<&str> = default_table
            .keys()
            .filter(|k| target_table.get(k).is_none())
            .collect();
        missing.sort_unstable();

        // Find orphaned keys (in target but not in default)
        let mut orphaned: Vec<&str> = target_table
            .keys()
            .filter(|k| default_table.get(k).is_none())
            .collect();
        orphaned.sort_unstable();

        println!("\nMissing in {target_locale} ({}):", missing.len());
        if missing.is_empty() {
            println!("  (none)");
        } else {
            for key in &missing {
                println!("  {key}");
            }
        }

        println!("\nOrphaned in {target_locale} ({}):", orphaned.len());
        if orphaned.is_empty() {
            println!("  (none)");
        } else {
            for key in &orphaned {
                println!("  {key}");
            }
        }

        let total = default_table.len();
        let covered = total.saturating_sub(missing.len());
        let pct = if total == 0 {
            100.0f64
        } else {
            covered as f64 / total as f64 * 100.0
        };
        println!("\nCoverage: {:.1}% ({}/{})", pct, covered, total);
        missing_translations = missing.len();
        if missing_translations > 0 {
            println!("Result: {missing_translations} missing translations");
        } else {
            println!("Result: all translations present");
        }
    }

    println!("\nResult: {} errors, {} warnings", error_count, warning_count);

    if error_count > 0 || missing_translations > 0 {
        std::process::exit(1);
    }
}

// ── Shared helper: discover project and scan catalog ──────────────────────────

fn load_project_and_catalog(
    project_flag: Option<String>,
) -> Option<(ProjectContext, AssetCatalog)> {
    let project_toml = project_flag
        .map(std::path::PathBuf::from)
        .or_else(|| discover_project_toml(&std::env::current_dir().unwrap_or_default()));

    let toml_path = match project_toml {
        Some(p) => p,
        None => {
            eprintln!("Error: No project.toml found");
            return None;
        }
    };

    let ctx = match ProjectContext::load(&toml_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error loading project.toml: {e}");
            return None;
        }
    };

    let scan_dirs = ScanDirs {
        project_root: ctx.root().to_path_buf(),
        rooms: ctx.rooms_dir(),
        dialogs: ctx.dialogs_dir(),
        items: ctx.items_dir(),
        art: ctx.art_dir(),
        audio: ctx.audio_dir(),
        scripts: ctx.scripts_dir(),
        plugins: ctx.plugins_dir(),
        locales: ctx.locales_dir(),
    };
    let catalog = AssetCatalog::scan(&scan_dirs);

    Some((ctx, catalog))
}

// ── virelai build ─────────────────────────────────────────────────────────────

fn run_build(project_flag: Option<String>, target: &str, release: bool) {
    let (ctx, catalog) = match load_project_and_catalog(project_flag) {
        Some(pair) => pair,
        None => {
            std::process::exit(1);
        }
    };

    println!(
        "Virelai build: {} v{} [target={target}, release={release}]",
        ctx.project_name(),
        ctx.project_version()
    );

    if target != "windows" {
        println!("Target '{target}' not yet supported");
        return;
    }

    // Create output directory
    let project_root = ctx.root().to_path_buf();
    let out_dir = project_root.join("build").join("windows");
    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        eprintln!("Failed to create output dir: {e}");
        std::process::exit(1);
    }

    // Pack assets into game.vpak
    let vpak_path = out_dir.join("game.vpak");
    match pack_catalog(&catalog, &vpak_path) {
        Ok(count) => println!("Packed {count} assets → {}", vpak_path.display()),
        Err(e) => {
            eprintln!("Pack failed: {e}");
            std::process::exit(1);
        }
    }

    // Copy engine binary
    let binary_name = "virelai.exe";
    let binary_src = if release {
        project_root.join("target").join("release").join(binary_name)
    } else {
        project_root.join("target").join("debug").join(binary_name)
    };

    // Fall back to the other profile if the preferred one doesn't exist
    let binary_src = if binary_src.is_file() {
        binary_src
    } else {
        let alt = if release {
            project_root.join("target").join("debug").join(binary_name)
        } else {
            project_root.join("target").join("release").join(binary_name)
        };
        if alt.is_file() {
            alt
        } else {
            eprintln!(
                "Engine binary not found. Build the project first with `cargo build` (release: {release})"
            );
            eprintln!("  Looked in: {}", binary_src.display());
            std::process::exit(1);
        }
    };

    let binary_dst = out_dir.join(binary_name);
    if let Err(e) = std::fs::copy(&binary_src, &binary_dst) {
        eprintln!("Failed to copy binary: {e}");
        std::process::exit(1);
    }
    println!("Copied binary  → {}", binary_dst.display());

    println!(
        "\nBuild complete: {} (target={target})",
        out_dir.display()
    );
}

// ── virelai pack ──────────────────────────────────────────────────────────────

fn run_pack(project_flag: Option<String>) {
    let (ctx, catalog) = match load_project_and_catalog(project_flag) {
        Some(pair) => pair,
        None => {
            std::process::exit(1);
        }
    };

    println!(
        "Virelai pack: {} v{}",
        ctx.project_name(),
        ctx.project_version()
    );

    let project_root = ctx.root().to_path_buf();
    let vpak_path = project_root.join("game.vpak");

    match pack_catalog(&catalog, &vpak_path) {
        Ok(count) => println!("Packed {count} assets → {}", vpak_path.display()),
        Err(e) => {
            eprintln!("Pack failed: {e}");
            std::process::exit(1);
        }
    }
}

// ── Shared pack helper ────────────────────────────────────────────────────────

fn pack_catalog(
    catalog: &AssetCatalog,
    vpak_path: &std::path::Path,
) -> Result<usize, String> {
    use virelai_asset::vpak::VpakWriter;

    let mut writer = VpakWriter::new(vpak_path)?;
    let entries = catalog.all_entries();

    for entry in entries {
        let data = std::fs::read(&entry.path)
            .map_err(|e| format!("Failed to read {}: {e}", entry.path.display()))?;
        writer.add_file(&entry.relative_path, &data)?;
    }

    let count = entries.len();
    writer.finish()?;
    Ok(count)
}
