//! Undo/redo command stack.

use std::collections::HashMap;

use crate::state::SelectedEntity;
use virelai_scene::room::*;

/// All reversible edit operations the editor can perform.
#[derive(Debug, Clone)]
pub enum EditCommand {
    MoveEntity {
        entity: SelectedEntity,
        old_pos: (f32, f32),
        new_pos: (f32, f32),
    },
    ResizeEntity {
        entity: SelectedEntity,
        old_rect: (f32, f32, f32, f32),
        new_rect: (f32, f32, f32, f32),
    },
    AddHotspot {
        index: usize,
        hotspot: HotspotDef,
    },
    DeleteHotspot {
        index: usize,
        hotspot: HotspotDef,
    },
    AddWalkArea {
        index: usize,
        walk_area: WalkAreaDef,
    },
    DeleteWalkArea {
        index: usize,
        walk_area: WalkAreaDef,
    },
    AddExit {
        index: usize,
        exit: ExitDef,
    },
    DeleteExit {
        index: usize,
        exit: ExitDef,
    },
    ModifyStringField {
        entity: SelectedEntity,
        field: &'static str,
        old_value: String,
        new_value: String,
    },
    ModifyFloatField {
        entity: SelectedEntity,
        field: &'static str,
        old_value: f32,
        new_value: f32,
    },
    ModifyOptionalStringField {
        entity: SelectedEntity,
        field: &'static str,
        old_value: Option<String>,
        new_value: Option<String>,
    },
    ModifyRegion {
        entity: SelectedEntity,
        old_region: (f32, f32, f32, f32),
        new_region: (f32, f32, f32, f32),
    },
    ModifyWalkTo {
        entity: SelectedEntity,
        old_value: Option<(f32, f32)>,
        new_value: Option<(f32, f32)>,
    },
    ModifyStringVec {
        entity: SelectedEntity,
        field: &'static str,
        old_value: Vec<String>,
        new_value: Vec<String>,
    },
    ModifyActions {
        entity: SelectedEntity,
        old_actions: HashMap<String, String>,
        new_actions: HashMap<String, String>,
    },
    AddWalkAreaVertex {
        area_index: usize,
        vertex_index: usize,
        vertex: (f32, f32),
    },
    DeleteWalkAreaVertex {
        area_index: usize,
        vertex_index: usize,
        vertex: (f32, f32),
    },
    AddWalkbehind {
        id: String,
        walkbehind: WalkbehindDef,
    },
    DeleteWalkbehind {
        id: String,
        walkbehind: WalkbehindDef,
    },
    AddLayer {
        index: usize,
        layer: LayerDef,
    },
    DeleteLayer {
        index: usize,
        layer: LayerDef,
    },
    ReorderLayer {
        old_index: usize,
        new_index: usize,
    },
    RenameEntity {
        entity: SelectedEntity,
        old_id: String,
        new_id: String,
    },
    DuplicateEntity {
        entity: SelectedEntity,
        new_id: String,
        duplicated_data: DuplicatedEntity,
    },
}

/// Holds a clone of the duplicated entity data so undo can remove it.
#[derive(Debug, Clone)]
pub enum DuplicatedEntity {
    Hotspot(HotspotDef),
    WalkArea(WalkAreaDef),
    Exit(ExitDef),
    Walkbehind(WalkbehindDef),
}

/// Undo/redo history stack.
pub struct UndoHistory {
    undo_stack: Vec<EditCommand>,
    redo_stack: Vec<EditCommand>,
}

impl Default for UndoHistory {
    fn default() -> Self {
        Self::new()
    }
}

impl UndoHistory {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Apply a command: execute forward on room, push to undo stack, clear redo stack.
    ///
    /// This is an associated function (not `&mut self`) to avoid conflicting borrows
    /// when `UndoHistory` and `RoomDef` are both fields of `EditorState`.
    pub fn apply(history: &mut UndoHistory, cmd: EditCommand, room: &mut RoomDef) {
        apply_command(&cmd, room);
        history.undo_stack.push(cmd);
        history.redo_stack.clear();
    }

    /// Undo last command: pop from undo, reverse on room, push to redo.
    ///
    /// Associated function -- see `apply()` note on borrow splitting.
    pub fn undo(history: &mut UndoHistory, room: &mut RoomDef) -> bool {
        if let Some(cmd) = history.undo_stack.pop() {
            reverse_command(&cmd, room);
            history.redo_stack.push(cmd);
            true
        } else {
            false
        }
    }

    /// Redo last undone command: pop from redo, apply forward, push to undo.
    ///
    /// Associated function -- see `apply()` note on borrow splitting.
    pub fn redo(history: &mut UndoHistory, room: &mut RoomDef) -> bool {
        if let Some(cmd) = history.redo_stack.pop() {
            apply_command(&cmd, room);
            history.undo_stack.push(cmd);
            true
        } else {
            false
        }
    }
}

/// Apply a command forward (execute).
fn apply_command(cmd: &EditCommand, room: &mut RoomDef) {
    match cmd {
        EditCommand::MoveEntity {
            entity, new_pos, ..
        } => match entity {
            SelectedEntity::Hotspot(id) => {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.region.0 = new_pos.0;
                    h.region.1 = new_pos.1;
                }
            }
            SelectedEntity::Exit(id) => {
                if let Some(e) = room.exits.iter_mut().find(|e| e.id == *id) {
                    e.region.0 = new_pos.0;
                    e.region.1 = new_pos.1;
                }
            }
            SelectedEntity::Walkbehind(image) => {
                if let Some(wb) = room.walkbehinds.iter_mut().find(|w| w.image == *image) {
                    wb.position = *new_pos;
                }
            }
            _ => {}
        },

        EditCommand::ResizeEntity {
            entity, new_rect, ..
        } => match entity {
            SelectedEntity::Hotspot(id) => {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.region = *new_rect;
                }
            }
            SelectedEntity::Exit(id) => {
                if let Some(e) = room.exits.iter_mut().find(|e| e.id == *id) {
                    e.region = *new_rect;
                }
            }
            _ => {}
        },

        EditCommand::AddHotspot { index, hotspot } => {
            room.hotspots.insert(*index, hotspot.clone());
        }
        EditCommand::DeleteHotspot { index, .. } => {
            room.hotspots.remove(*index);
        }

        EditCommand::AddWalkArea { index, walk_area } => {
            room.walk_areas.insert(*index, walk_area.clone());
        }
        EditCommand::DeleteWalkArea { index, .. } => {
            room.walk_areas.remove(*index);
        }

        EditCommand::AddExit { index, exit } => {
            room.exits.insert(*index, exit.clone());
        }
        EditCommand::DeleteExit { index, .. } => {
            room.exits.remove(*index);
        }

        EditCommand::ModifyStringField {
            entity,
            field,
            new_value,
            ..
        } => {
            set_string_field(room, entity, field, new_value);
        }

        EditCommand::ModifyFloatField {
            entity,
            field,
            new_value,
            ..
        } => {
            set_float_field(room, entity, field, *new_value);
        }

        EditCommand::ModifyOptionalStringField {
            entity,
            field,
            new_value,
            ..
        } => {
            set_optional_string_field(room, entity, field, new_value);
        }

        EditCommand::ModifyRegion {
            entity, new_region, ..
        } => match entity {
            SelectedEntity::Hotspot(id) => {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.region = *new_region;
                }
            }
            SelectedEntity::Exit(id) => {
                if let Some(e) = room.exits.iter_mut().find(|e| e.id == *id) {
                    e.region = *new_region;
                }
            }
            _ => {}
        },

        EditCommand::ModifyWalkTo {
            entity, new_value, ..
        } => {
            if let SelectedEntity::Hotspot(id) = entity {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.walk_to = *new_value;
                }
            }
        }

        EditCommand::ModifyStringVec {
            entity,
            field,
            new_value,
            ..
        } => {
            set_string_vec_field(room, entity, field, new_value);
        }

        EditCommand::ModifyActions {
            entity,
            new_actions,
            ..
        } => {
            if let SelectedEntity::Hotspot(id) = entity {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.actions = new_actions.clone();
                }
            }
        }

        EditCommand::AddWalkAreaVertex {
            area_index,
            vertex_index,
            vertex,
        } => {
            if let Some(wa) = room.walk_areas.get_mut(*area_index) {
                wa.polygon.insert(*vertex_index, *vertex);
            }
        }
        EditCommand::DeleteWalkAreaVertex {
            area_index,
            vertex_index,
            ..
        } => {
            if let Some(wa) = room.walk_areas.get_mut(*area_index) {
                if *vertex_index < wa.polygon.len() {
                    wa.polygon.remove(*vertex_index);
                }
            }
        }

        EditCommand::AddWalkbehind { walkbehind, .. } => {
            room.walkbehinds.push(walkbehind.clone());
        }
        EditCommand::DeleteWalkbehind { id, .. } => {
            room.walkbehinds.retain(|w| w.image != *id);
        }

        EditCommand::AddLayer { index, layer } => {
            room.layers.insert(*index, layer.clone());
        }
        EditCommand::DeleteLayer { index, .. } => {
            room.layers.remove(*index);
        }

        EditCommand::ReorderLayer {
            old_index,
            new_index,
        } => {
            if *old_index < room.layers.len() && *new_index < room.layers.len() {
                let layer = room.layers.remove(*old_index);
                room.layers.insert(*new_index, layer);
            }
        }

        EditCommand::RenameEntity {
            entity, new_id, ..
        } => {
            rename_entity(room, entity, new_id);
        }

        EditCommand::DuplicateEntity {
            new_id,
            duplicated_data,
            ..
        } => {
            add_duplicated(room, new_id, duplicated_data);
        }
    }
}

/// Reverse a command (undo).
fn reverse_command(cmd: &EditCommand, room: &mut RoomDef) {
    match cmd {
        EditCommand::MoveEntity {
            entity, old_pos, ..
        } => match entity {
            SelectedEntity::Hotspot(id) => {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.region.0 = old_pos.0;
                    h.region.1 = old_pos.1;
                }
            }
            SelectedEntity::Exit(id) => {
                if let Some(e) = room.exits.iter_mut().find(|e| e.id == *id) {
                    e.region.0 = old_pos.0;
                    e.region.1 = old_pos.1;
                }
            }
            SelectedEntity::Walkbehind(image) => {
                if let Some(wb) = room.walkbehinds.iter_mut().find(|w| w.image == *image) {
                    wb.position = *old_pos;
                }
            }
            _ => {}
        },

        EditCommand::ResizeEntity {
            entity, old_rect, ..
        } => match entity {
            SelectedEntity::Hotspot(id) => {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.region = *old_rect;
                }
            }
            SelectedEntity::Exit(id) => {
                if let Some(e) = room.exits.iter_mut().find(|e| e.id == *id) {
                    e.region = *old_rect;
                }
            }
            _ => {}
        },

        // Reverse of add = delete, reverse of delete = add
        EditCommand::AddHotspot { index, .. } => {
            room.hotspots.remove(*index);
        }
        EditCommand::DeleteHotspot { index, hotspot } => {
            room.hotspots.insert(*index, hotspot.clone());
        }

        EditCommand::AddWalkArea { index, .. } => {
            room.walk_areas.remove(*index);
        }
        EditCommand::DeleteWalkArea { index, walk_area } => {
            room.walk_areas.insert(*index, walk_area.clone());
        }

        EditCommand::AddExit { index, .. } => {
            room.exits.remove(*index);
        }
        EditCommand::DeleteExit { index, exit } => {
            room.exits.insert(*index, exit.clone());
        }

        EditCommand::ModifyStringField {
            entity,
            field,
            old_value,
            ..
        } => {
            set_string_field(room, entity, field, old_value);
        }

        EditCommand::ModifyFloatField {
            entity,
            field,
            old_value,
            ..
        } => {
            set_float_field(room, entity, field, *old_value);
        }

        EditCommand::ModifyOptionalStringField {
            entity,
            field,
            old_value,
            ..
        } => {
            set_optional_string_field(room, entity, field, old_value);
        }

        EditCommand::ModifyRegion {
            entity, old_region, ..
        } => match entity {
            SelectedEntity::Hotspot(id) => {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.region = *old_region;
                }
            }
            SelectedEntity::Exit(id) => {
                if let Some(e) = room.exits.iter_mut().find(|e| e.id == *id) {
                    e.region = *old_region;
                }
            }
            _ => {}
        },

        EditCommand::ModifyWalkTo {
            entity, old_value, ..
        } => {
            if let SelectedEntity::Hotspot(id) = entity {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.walk_to = *old_value;
                }
            }
        }

        EditCommand::ModifyStringVec {
            entity,
            field,
            old_value,
            ..
        } => {
            set_string_vec_field(room, entity, field, old_value);
        }

        EditCommand::ModifyActions {
            entity,
            old_actions,
            ..
        } => {
            if let SelectedEntity::Hotspot(id) = entity {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.actions = old_actions.clone();
                }
            }
        }

        EditCommand::AddWalkAreaVertex {
            area_index,
            vertex_index,
            ..
        } => {
            if let Some(wa) = room.walk_areas.get_mut(*area_index) {
                if *vertex_index < wa.polygon.len() {
                    wa.polygon.remove(*vertex_index);
                }
            }
        }
        EditCommand::DeleteWalkAreaVertex {
            area_index,
            vertex_index,
            vertex,
        } => {
            if let Some(wa) = room.walk_areas.get_mut(*area_index) {
                wa.polygon.insert(*vertex_index, *vertex);
            }
        }

        EditCommand::AddWalkbehind { id, .. } => {
            room.walkbehinds.retain(|w| w.image != *id);
        }
        EditCommand::DeleteWalkbehind { walkbehind, .. } => {
            room.walkbehinds.push(walkbehind.clone());
        }

        EditCommand::AddLayer { index, .. } => {
            room.layers.remove(*index);
        }
        EditCommand::DeleteLayer { index, layer } => {
            room.layers.insert(*index, layer.clone());
        }

        EditCommand::ReorderLayer {
            old_index,
            new_index,
        } => {
            // Reverse: move from new_index back to old_index
            if *new_index < room.layers.len() && *old_index <= room.layers.len() {
                let layer = room.layers.remove(*new_index);
                room.layers.insert(*old_index, layer);
            }
        }

        EditCommand::RenameEntity {
            entity,
            old_id,
            new_id,
        } => {
            // After forward apply, the entity has new_id. Undo restores old_id.
            // We find by new_id (current state) and set back to old_id.
            match entity {
                SelectedEntity::Hotspot(_) => {
                    if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *new_id) {
                        h.id = old_id.clone();
                    }
                }
                SelectedEntity::WalkArea(_) => {
                    if let Some(wa) = room.walk_areas.iter_mut().find(|w| w.id == *new_id) {
                        wa.id = old_id.clone();
                    }
                }
                SelectedEntity::Exit(_) => {
                    if let Some(e) = room.exits.iter_mut().find(|e| e.id == *new_id) {
                        e.id = old_id.clone();
                    }
                }
                _ => {}
            }
        }

        EditCommand::DuplicateEntity {
            new_id,
            duplicated_data,
            ..
        } => {
            remove_duplicated(room, new_id, duplicated_data);
        }
    }
}

// --- Helper functions for field mutation ---

fn set_string_field(room: &mut RoomDef, entity: &SelectedEntity, field: &str, value: &str) {
    match entity {
        SelectedEntity::Hotspot(id) => {
            if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                match field {
                    "name" => h.name = value.to_string(),
                    "id" => h.id = value.to_string(),
                    _ => {}
                }
            }
        }
        SelectedEntity::Exit(id) => {
            if let Some(e) = room.exits.iter_mut().find(|e| e.id == *id) {
                match field {
                    "target_room" => e.target_room = value.to_string(),
                    "transition" => e.transition = value.to_string(),
                    "id" => e.id = value.to_string(),
                    _ => {}
                }
            }
        }
        SelectedEntity::WalkArea(id) => {
            if let Some(wa) = room.walk_areas.iter_mut().find(|w| w.id == *id) {
                if field == "id" {
                    wa.id = value.to_string();
                }
            }
        }
        _ => {}
    }
}

fn set_float_field(room: &mut RoomDef, entity: &SelectedEntity, field: &str, value: f32) {
    match entity {
        SelectedEntity::Layer(idx) => {
            if let Some(l) = room.layers.get_mut(*idx) {
                match field {
                    "scroll_factor" => l.scroll_factor = value,
                    "depth" => l.depth = value,
                    _ => {}
                }
            }
        }
        SelectedEntity::Walkbehind(image) => {
            if let Some(wb) = room.walkbehinds.iter_mut().find(|w| w.image == *image) {
                if field == "baseline_y" {
                    wb.baseline_y = value;
                }
            }
        }
        _ => {}
    }
}

fn set_optional_string_field(
    room: &mut RoomDef,
    entity: &SelectedEntity,
    field: &str,
    value: &Option<String>,
) {
    if let SelectedEntity::Hotspot(id) = entity {
        if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
            match field {
                "dialog_ref" => h.dialog_ref = value.clone(),
                "pickup_item" => h.pickup_item = value.clone(),
                "script_hooks" => h.script_hooks = value.clone(),
                _ => {}
            }
        }
    }
}

fn set_string_vec_field(
    room: &mut RoomDef,
    entity: &SelectedEntity,
    field: &str,
    value: &[String],
) {
    if let SelectedEntity::Hotspot(id) = entity {
        if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
            match field {
                "visible_when" => h.visible_when = value.to_vec(),
                "interactable_when" => h.interactable_when = value.to_vec(),
                _ => {}
            }
        }
    }
}

fn rename_entity(room: &mut RoomDef, entity: &SelectedEntity, new_id: &str) {
    match entity {
        SelectedEntity::Hotspot(id) => {
            if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                h.id = new_id.to_string();
            }
        }
        SelectedEntity::WalkArea(id) => {
            if let Some(wa) = room.walk_areas.iter_mut().find(|w| w.id == *id) {
                wa.id = new_id.to_string();
            }
        }
        SelectedEntity::Exit(id) => {
            if let Some(e) = room.exits.iter_mut().find(|e| e.id == *id) {
                e.id = new_id.to_string();
            }
        }
        _ => {}
    }
}

fn add_duplicated(room: &mut RoomDef, new_id: &str, data: &DuplicatedEntity) {
    match data {
        DuplicatedEntity::Hotspot(h) => {
            let mut dup = h.clone();
            dup.id = new_id.to_string();
            room.hotspots.push(dup);
        }
        DuplicatedEntity::WalkArea(wa) => {
            let mut dup = wa.clone();
            dup.id = new_id.to_string();
            room.walk_areas.push(dup);
        }
        DuplicatedEntity::Exit(e) => {
            let mut dup = e.clone();
            dup.id = new_id.to_string();
            room.exits.push(dup);
        }
        DuplicatedEntity::Walkbehind(wb) => {
            room.walkbehinds.push(wb.clone());
        }
    }
}

fn remove_duplicated(room: &mut RoomDef, new_id: &str, data: &DuplicatedEntity) {
    match data {
        DuplicatedEntity::Hotspot(_) => {
            room.hotspots.retain(|h| h.id != new_id);
        }
        DuplicatedEntity::WalkArea(_) => {
            room.walk_areas.retain(|w| w.id != new_id);
        }
        DuplicatedEntity::Exit(_) => {
            room.exits.retain(|e| e.id != new_id);
        }
        DuplicatedEntity::Walkbehind(wb) => {
            room.walkbehinds.retain(|w| w.image != wb.image);
        }
    }
}
