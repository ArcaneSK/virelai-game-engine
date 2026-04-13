use std::collections::HashMap;
use crate::room::RoomDef;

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

    pub fn load_room_from_ron(&mut self, ron_str: &str) -> Result<String, String> {
        let room = RoomDef::from_ron(ron_str)?;
        let id = room.id.clone();
        self.rooms.insert(id.clone(), room);
        Ok(id)
    }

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

    /// Get all room IDs. Used by debug console for tab completion and room listing.
    pub fn room_ids(&self) -> Vec<String> {
        self.rooms.keys().cloned().collect()
    }
}

impl Default for SceneManager {
    fn default() -> Self {
        Self::new()
    }
}
