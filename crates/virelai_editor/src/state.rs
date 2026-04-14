//! Editor state management.

use std::path::PathBuf;

use virelai_asset::catalog::{AssetEntry, AssetType};
use virelai_core::Vector2;
use virelai_dialog::dialog::DialogFile;
use virelai_scene::room::RoomDef;

use crate::undo::UndoHistory;

/// Cached folder tree node for the asset browser.
#[derive(Debug, Clone)]
pub struct FolderNode {
    pub name: String,
    pub path: PathBuf,
    pub children: Vec<FolderNode>,
}

/// Identifies which entity is selected in the scene tree or viewport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectedEntity {
    /// Layer by positional index (layers lack unique IDs; image paths may be shared).
    Layer(usize),
    /// Hotspot by id.
    Hotspot(String),
    /// Walk area by id.
    WalkArea(String),
    /// Exit by id.
    Exit(String),
    /// Walk-behind by image path (unique within room).
    Walkbehind(String),
}

/// Current editing mode determines how viewport clicks are interpreted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditMode {
    Select,
    PlaceHotspot,
    EditWalkArea,
    PlaceExit,
    PlaceWalkbehind,
}

/// Top-level editor mode — whether we are on the welcome screen or editing a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorMode {
    Welcome,
    Project,
}

/// Which tab is active in the bottom panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottomTab {
    Console,
    AssetBrowser,
    AnimationPreview,
    DialogGraph,
    Scripts,
}

/// Central editor state. All mutable editor data lives here.
pub struct EditorState {
    // Room data
    pub current_room: Option<RoomDef>,
    pub current_room_path: Option<PathBuf>,
    pub dirty: bool,

    // Selection
    pub selected_entity: Option<SelectedEntity>,
    pub hover_entity: Option<SelectedEntity>,

    // Edit mode
    pub mode: EditMode,
    pub drawing_rect: Option<(Vector2, Vector2)>,
    pub drawing_polygon: Vec<(f32, f32)>,
    /// When dragging a single walk area vertex: (walk_area_id, vertex_index)
    pub dragging_vertex: Option<(String, usize)>,

    // Viewport
    pub camera_offset: Vector2,
    pub zoom_level: f32,
    pub grid_visible: bool,
    pub snap_to_grid: bool,
    pub grid_size: f32,

    // Overlay visibility
    pub show_hotspots: bool,
    pub show_walkareas: bool,
    pub show_exits: bool,
    pub show_walkbehinds: bool,

    // Undo
    pub undo_history: UndoHistory,

    // Bottom tabs
    pub active_tab: BottomTab,
    pub asset_browser_filter: AssetType,
    pub selected_asset: Option<String>,

    // Animation preview
    pub anim_sheet_path: Option<String>,
    pub anim_cell_width: u32,
    pub anim_cell_height: u32,
    pub anim_frame_rate: f32,
    pub anim_playing: bool,
    pub anim_current_frame: usize,
    pub anim_elapsed: f32,

    // Console
    pub console_input: String,
    pub console_output: Vec<String>,

    // Viewport rect (set by render loop, read by overlays).
    /// (left, top, width, height) in screen pixels.
    pub viewport_rect: Option<(f32, f32, f32, f32)>,

    // Dialog graph
    pub dialog_graph_path: Option<String>,
    pub dialog_graph_input: String,
    pub dialog_graph_file: Option<DialogFile>,
    pub dialog_graph_offset: Vector2,
    pub dialog_graph_zoom: f32,

    // Asset catalog (populated at startup or on project load)
    pub asset_entries: Vec<AssetEntry>,

    // Project path (used for play button, save/load)
    pub project_path: Option<PathBuf>,
    pub rooms_dir: Option<PathBuf>,

    // Menu dialogs
    pub show_new_room_dialog: bool,
    pub new_room_id_input: String,
    pub show_open_room_dialog: bool,
    pub show_save_as_dialog: bool,
    pub save_as_input: String,
    pub show_unsaved_changes_dialog: bool,
    pub pending_close: bool,

    // Project management
    pub editor_mode: EditorMode,
    pub project_context: Option<virelai_project::context::ProjectContext>,
    pub recent_projects: virelai_project::recent_projects::RecentProjectsList,

    // Asset browser folder navigation
    pub current_folder: std::path::PathBuf,
    pub folder_tree_expanded: std::collections::HashSet<std::path::PathBuf>,
    pub cached_folder_tree: Option<FolderNode>,
    pub drag_payload: Option<String>,

    // Welcome screen
    pub new_project_name: String,
    pub new_project_path: String,

    // File picker
    pub show_file_picker: bool,
    pub pending_open_project: Option<std::path::PathBuf>,

    // Project menu dialogs
    pub show_new_project_dialog: bool,
    pub show_project_settings: bool,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            current_room: None,
            current_room_path: None,
            dirty: false,
            selected_entity: None,
            hover_entity: None,
            mode: EditMode::Select,
            drawing_rect: None,
            dragging_vertex: None,
            drawing_polygon: Vec::new(),
            camera_offset: Vector2::ZERO,
            zoom_level: 1.0,
            grid_visible: false,
            snap_to_grid: false,
            grid_size: 8.0,
            show_hotspots: true,
            show_walkareas: true,
            show_exits: true,
            show_walkbehinds: true,
            undo_history: UndoHistory::new(),
            active_tab: BottomTab::Console,
            asset_browser_filter: AssetType::Texture,
            selected_asset: None,
            anim_sheet_path: None,
            anim_cell_width: 32,
            anim_cell_height: 32,
            anim_frame_rate: 10.0,
            anim_playing: false,
            anim_current_frame: 0,
            anim_elapsed: 0.0,
            console_input: String::new(),
            console_output: Vec::new(),
            viewport_rect: None,
            dialog_graph_path: None,
            dialog_graph_input: String::new(),
            dialog_graph_file: None,
            dialog_graph_offset: Vector2::ZERO,
            dialog_graph_zoom: 1.0,
            asset_entries: Vec::new(),
            project_path: None,
            rooms_dir: None,
            show_new_room_dialog: false,
            new_room_id_input: String::new(),
            show_open_room_dialog: false,
            show_save_as_dialog: false,
            save_as_input: String::new(),
            show_unsaved_changes_dialog: false,
            pending_close: false,
            editor_mode: EditorMode::Welcome,
            project_context: None,
            recent_projects: virelai_project::recent_projects::RecentProjectsList::default(),
            current_folder: std::path::PathBuf::new(),
            folder_tree_expanded: std::collections::HashSet::new(),
            cached_folder_tree: None,
            drag_payload: None,
            new_project_name: String::new(),
            new_project_path: std::env::current_dir()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            show_file_picker: false,
            pending_open_project: None,
            show_new_project_dialog: false,
            show_project_settings: false,
        }
    }
}
