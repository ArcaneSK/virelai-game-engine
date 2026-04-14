//! Scene tree panel showing room hierarchy.

use crate::state::{EditorState, SelectedEntity};
use crate::undo::{DuplicatedEntity, EditCommand, UndoHistory};

/// Draw the scene tree left panel.
#[allow(deprecated)]
pub fn show_scene_tree(ctx: &egui::Context, state: &mut EditorState) {
    #[allow(deprecated)]
    egui::SidePanel::left("scene_tree")
        .default_width(200.0)
        .show(ctx, |ui| {
            ui.heading("Scene Tree");
            ui.separator();

            let Some(room) = &state.current_room else {
                ui.label("No room loaded.");
                return;
            };

            // Room root node.
            ui.strong(&room.id);
            ui.separator();

            // Snapshot data we need for building the tree UI, to avoid holding
            // an immutable borrow on state.current_room while we also need to
            // mutate state.selected_entity.
            let layer_info: Vec<(usize, String)> = room
                .layers
                .iter()
                .enumerate()
                .map(|(i, l)| (i, l.image.clone()))
                .collect();
            let hotspot_info: Vec<(String, String)> = room
                .hotspots
                .iter()
                .map(|h| (h.id.clone(), h.name.clone()))
                .collect();
            let walkarea_info: Vec<String> = room.walk_areas.iter().map(|w| w.id.clone()).collect();
            let exit_info: Vec<(String, String)> = room
                .exits
                .iter()
                .map(|e| (e.id.clone(), e.target_room.clone()))
                .collect();
            let walkbehind_info: Vec<String> =
                room.walkbehinds.iter().map(|w| w.image.clone()).collect();

            // Deferred actions from context menus (applied after UI building).
            let mut deferred_action: Option<DeferredAction> = None;

            // --- Layers ---
            ui.horizontal(|ui| {
                ui.label(format!("Layers ({})", layer_info.len()));
                if ui.small_button("+").on_hover_text("Add Layer").clicked() {
                    deferred_action = Some(DeferredAction::AddLayer);
                }
            });
            egui::CollapsingHeader::new("Layers")
                .default_open(true)
                .show(ui, |ui| {
                    for (idx, image) in &layer_info {
                        let entity = SelectedEntity::Layer(*idx);
                        let selected = state.selected_entity.as_ref() == Some(&entity);
                        let label = if image.is_empty() {
                            format!("[layer {}]", idx)
                        } else {
                            image.clone()
                        };
                        let response = ui.selectable_label(selected, &label);
                        if response.clicked() {
                            state.selected_entity = Some(entity.clone());
                        }
                        response.context_menu(|ui| {
                            if ui.button("Delete").clicked() {
                                deferred_action = Some(DeferredAction::DeleteLayer(*idx));
                                ui.close();
                            }
                        });
                    }
                });

            // --- Hotspots ---
            egui::CollapsingHeader::new(format!("Hotspots ({})", hotspot_info.len()))
                .default_open(true)
                .show(ui, |ui| {
                    for (id, name) in &hotspot_info {
                        let entity = SelectedEntity::Hotspot(id.clone());
                        let selected = state.selected_entity.as_ref() == Some(&entity);
                        let label = if name.is_empty() { id } else { name };
                        let response = ui.selectable_label(selected, label);
                        if response.clicked() {
                            state.selected_entity = Some(entity.clone());
                        }
                        response.context_menu(|ui| {
                            if ui.button("Delete").clicked() {
                                deferred_action =
                                    Some(DeferredAction::DeleteHotspot(id.clone()));
                                ui.close();
                            }
                            if ui.button("Duplicate").clicked() {
                                deferred_action =
                                    Some(DeferredAction::DuplicateHotspot(id.clone()));
                                ui.close();
                            }
                        });
                    }
                });

            // --- Walk Areas ---
            egui::CollapsingHeader::new(format!("Walk Areas ({})", walkarea_info.len()))
                .default_open(true)
                .show(ui, |ui| {
                    for id in &walkarea_info {
                        let entity = SelectedEntity::WalkArea(id.clone());
                        let selected = state.selected_entity.as_ref() == Some(&entity);
                        let response = ui.selectable_label(selected, id);
                        if response.clicked() {
                            state.selected_entity = Some(entity.clone());
                        }
                        response.context_menu(|ui| {
                            if ui.button("Delete").clicked() {
                                deferred_action =
                                    Some(DeferredAction::DeleteWalkArea(id.clone()));
                                ui.close();
                            }
                            if ui.button("Duplicate").clicked() {
                                deferred_action =
                                    Some(DeferredAction::DuplicateWalkArea(id.clone()));
                                ui.close();
                            }
                        });
                    }
                });

            // --- Exits ---
            egui::CollapsingHeader::new(format!("Exits ({})", exit_info.len()))
                .default_open(true)
                .show(ui, |ui| {
                    for (id, target) in &exit_info {
                        let entity = SelectedEntity::Exit(id.clone());
                        let selected = state.selected_entity.as_ref() == Some(&entity);
                        let label = format!("{} -> {}", id, target);
                        let response = ui.selectable_label(selected, &label);
                        if response.clicked() {
                            state.selected_entity = Some(entity.clone());
                        }
                        response.context_menu(|ui| {
                            if ui.button("Delete").clicked() {
                                deferred_action =
                                    Some(DeferredAction::DeleteExit(id.clone()));
                                ui.close();
                            }
                            if ui.button("Duplicate").clicked() {
                                deferred_action =
                                    Some(DeferredAction::DuplicateExit(id.clone()));
                                ui.close();
                            }
                        });
                    }
                });

            // --- Walkbehinds ---
            egui::CollapsingHeader::new(format!("Walk-behinds ({})", walkbehind_info.len()))
                .default_open(true)
                .show(ui, |ui| {
                    for image in &walkbehind_info {
                        let entity = SelectedEntity::Walkbehind(image.clone());
                        let selected = state.selected_entity.as_ref() == Some(&entity);
                        let response = ui.selectable_label(selected, image);
                        if response.clicked() {
                            state.selected_entity = Some(entity.clone());
                        }
                        response.context_menu(|ui| {
                            if ui.button("Delete").clicked() {
                                deferred_action =
                                    Some(DeferredAction::DeleteWalkbehind(image.clone()));
                                ui.close();
                            }
                        });
                    }
                });

            // Apply deferred actions (needs mutable access to room + undo).
            if let Some(action) = deferred_action {
                apply_deferred_action(state, action);
            }
        });
}

/// Actions deferred from context menus to avoid borrow conflicts.
enum DeferredAction {
    AddLayer,
    DeleteLayer(usize),
    DeleteHotspot(String),
    DuplicateHotspot(String),
    DeleteWalkArea(String),
    DuplicateWalkArea(String),
    DeleteExit(String),
    DuplicateExit(String),
    DeleteWalkbehind(String),
}

fn apply_deferred_action(state: &mut EditorState, action: DeferredAction) {
    let Some(room) = &mut state.current_room else {
        return;
    };

    match action {
        DeferredAction::AddLayer => {
            let layer = virelai_scene::room::LayerDef {
                image: String::new(),
                scroll_factor: 1.0,
                depth: room.layers.len() as f32,
            };
            let index = room.layers.len();
            let cmd = EditCommand::AddLayer { index, layer };
            UndoHistory::apply(&mut state.undo_history, cmd, room);
            state.selected_entity = Some(SelectedEntity::Layer(index));
            state.dirty = true;
        }
        DeferredAction::DeleteLayer(idx) => {
            if idx < room.layers.len() {
                let layer = room.layers[idx].clone();
                let cmd = EditCommand::DeleteLayer { index: idx, layer };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.selected_entity = None;
                state.dirty = true;
            }
        }
        DeferredAction::DeleteHotspot(id) => {
            if let Some(idx) = room.hotspots.iter().position(|h| h.id == id) {
                let hotspot = room.hotspots[idx].clone();
                let cmd = EditCommand::DeleteHotspot {
                    index: idx,
                    hotspot,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.selected_entity = None;
                state.dirty = true;
            }
        }
        DeferredAction::DuplicateHotspot(id) => {
            if let Some(h) = room.hotspots.iter().find(|h| h.id == id) {
                let new_id = format!("{}_copy", id);
                let data = DuplicatedEntity::Hotspot(h.clone());
                let cmd = EditCommand::DuplicateEntity {
                    entity: SelectedEntity::Hotspot(id),
                    new_id: new_id.clone(),
                    duplicated_data: data,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.selected_entity = Some(SelectedEntity::Hotspot(new_id));
                state.dirty = true;
            }
        }
        DeferredAction::DeleteWalkArea(id) => {
            if let Some(idx) = room.walk_areas.iter().position(|w| w.id == id) {
                let walk_area = room.walk_areas[idx].clone();
                let cmd = EditCommand::DeleteWalkArea {
                    index: idx,
                    walk_area,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.selected_entity = None;
                state.dirty = true;
            }
        }
        DeferredAction::DuplicateWalkArea(id) => {
            if let Some(wa) = room.walk_areas.iter().find(|w| w.id == id) {
                let new_id = format!("{}_copy", id);
                let data = DuplicatedEntity::WalkArea(wa.clone());
                let cmd = EditCommand::DuplicateEntity {
                    entity: SelectedEntity::WalkArea(id),
                    new_id: new_id.clone(),
                    duplicated_data: data,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.selected_entity = Some(SelectedEntity::WalkArea(new_id));
                state.dirty = true;
            }
        }
        DeferredAction::DeleteExit(id) => {
            if let Some(idx) = room.exits.iter().position(|e| e.id == id) {
                let exit = room.exits[idx].clone();
                let cmd = EditCommand::DeleteExit { index: idx, exit };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.selected_entity = None;
                state.dirty = true;
            }
        }
        DeferredAction::DuplicateExit(id) => {
            if let Some(e) = room.exits.iter().find(|e| e.id == id) {
                let new_id = format!("{}_copy", id);
                let data = DuplicatedEntity::Exit(e.clone());
                let cmd = EditCommand::DuplicateEntity {
                    entity: SelectedEntity::Exit(id),
                    new_id: new_id.clone(),
                    duplicated_data: data,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.selected_entity = Some(SelectedEntity::Exit(new_id));
                state.dirty = true;
            }
        }
        DeferredAction::DeleteWalkbehind(image) => {
            if let Some(wb) = room.walkbehinds.iter().find(|w| w.image == image) {
                let walkbehind = wb.clone();
                let cmd = EditCommand::DeleteWalkbehind {
                    id: image,
                    walkbehind,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.selected_entity = None;
                state.dirty = true;
            }
        }
    }
}
