//! File I/O operations (load/save rooms, assets).

use std::path::Path;

use virelai_scene::room::RoomDef;

/// Load a room from a RON file.
pub fn load_room(path: &Path) -> Result<RoomDef, String> {
    RoomDef::from_file(path)
}

/// Save a room to a RON file with pretty formatting.
pub fn save_room(room: &RoomDef, path: &Path) -> Result<(), String> {
    let ron_str = room.to_ron()?;
    std::fs::write(path, &ron_str).map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

/// Create a blank room with sensible defaults.
pub fn new_room(id: &str) -> RoomDef {
    RoomDef {
        id: id.to_string(),
        background_color: (0.2, 0.2, 0.3, 1.0),
        layers: Vec::new(),
        walk_areas: Vec::new(),
        walkbehinds: Vec::new(),
        hotspots: Vec::new(),
        exits: Vec::new(),
        music: None,
    }
}
