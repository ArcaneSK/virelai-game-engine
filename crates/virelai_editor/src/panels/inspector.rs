//! Property inspector panel for selected objects.

use crate::state::{EditorState, SelectedEntity};
use crate::undo::{EditCommand, UndoHistory};

/// Draw the inspector right panel.
pub fn show_inspector(ctx: &egui::Context, state: &mut EditorState) {
    // Clear drag payload on pointer release (global safety net).
    if state.drag_payload.is_some() && ctx.input(|i| i.pointer.any_released()) {
        state.drag_payload = None;
    }

    #[allow(deprecated)]
    egui::SidePanel::right("inspector")
        .default_width(280.0)
        .show(ctx, |ui| {
            ui.heading("Inspector");
            ui.separator();

            let selected = state.selected_entity.clone();
            let Some(entity) = selected else {
                ui.label("Nothing selected.");
                return;
            };

            match &entity {
                SelectedEntity::Hotspot(id) => {
                    show_hotspot_inspector(ui, state, id.clone());
                }
                SelectedEntity::WalkArea(id) => {
                    show_walkarea_inspector(ui, state, id.clone());
                }
                SelectedEntity::Exit(id) => {
                    show_exit_inspector(ui, state, id.clone());
                }
                SelectedEntity::Layer(idx) => {
                    show_layer_inspector(ui, state, *idx);
                }
                SelectedEntity::Walkbehind(image) => {
                    show_walkbehind_inspector(ui, state, image.clone());
                }
            }
        });
}

fn show_hotspot_inspector(ui: &mut egui::Ui, state: &mut EditorState, id: String) {
    // Extract current values from room (immutable read).
    let Some(room) = &state.current_room else {
        return;
    };
    let Some(h) = room.hotspots.iter().find(|h| h.id == id) else {
        ui.label("Hotspot not found.");
        return;
    };

    let mut cur_region = h.region;
    let mut cur_walk_to = h.walk_to;
    let mut cur_dialog_ref = h.dialog_ref.clone().unwrap_or_default();
    let mut cur_pickup_item = h.pickup_item.clone().unwrap_or_default();
    let mut cur_script_hooks = h.script_hooks.clone().unwrap_or_default();
    let mut cur_visible_when = h.visible_when.join(", ");
    let mut cur_interactable_when = h.interactable_when.join(", ");
    let old_actions = h.actions.clone();
    let actual_id = h.id.clone();
    let actual_name = h.name.clone();

    ui.label("Hotspot");
    ui.separator();

    // ID field — use persistent egui temp state so typing isn't overwritten each frame.
    let edit_id_key = ui.id().with("hotspot_id_edit");
    let mut editing_id: String = ui.data_mut(|d| {
        d.get_temp::<String>(edit_id_key).unwrap_or_else(|| actual_id.clone())
    });
    ui.horizontal(|ui| {
        ui.label("ID:");
        let response = ui.text_edit_singleline(&mut editing_id);
        ui.data_mut(|d| d.insert_temp(edit_id_key, editing_id.clone()));
        if response.lost_focus() {
            if editing_id != actual_id && !editing_id.trim().is_empty() {
                commit_string_field(state, &id, "id", &actual_id, &editing_id);
                state.selected_entity = Some(SelectedEntity::Hotspot(editing_id.clone()));
            }
            let refreshed_id = state.current_room.as_ref()
                .and_then(|r| r.hotspots.iter().find(|h| h.id == id || h.id == editing_id))
                .map(|h| h.id.clone())
                .unwrap_or_default();
            ui.data_mut(|d| d.insert_temp(edit_id_key, refreshed_id));
        }
    });

    // Name field — same persistent pattern.
    let edit_name_key = ui.id().with("hotspot_name_edit");
    let mut editing_name: String = ui.data_mut(|d| {
        d.get_temp::<String>(edit_name_key).unwrap_or_else(|| actual_name.clone())
    });
    ui.horizontal(|ui| {
        ui.label("Name:");
        let response = ui.text_edit_singleline(&mut editing_name);
        ui.data_mut(|d| d.insert_temp(edit_name_key, editing_name.clone()));
        if response.lost_focus() && editing_name != actual_name {
            commit_string_field(state, &id, "name", &actual_name, &editing_name);
            let refreshed = state.current_room.as_ref()
                .and_then(|r| r.hotspots.iter().find(|h| h.id == id))
                .map(|h| h.name.clone())
                .unwrap_or_default();
            ui.data_mut(|d| d.insert_temp(edit_name_key, refreshed));
        }
    });

    // Region (x, y, w, h).
    ui.label("Region:");
    let old_region = cur_region;
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label("x:");
        changed |= ui.add(egui::DragValue::new(&mut cur_region.0).speed(1.0)).changed();
        ui.label("y:");
        changed |= ui.add(egui::DragValue::new(&mut cur_region.1).speed(1.0)).changed();
    });
    ui.horizontal(|ui| {
        ui.label("w:");
        changed |= ui
            .add(egui::DragValue::new(&mut cur_region.2).speed(1.0).range(1.0..=f32::MAX))
            .changed();
        ui.label("h:");
        changed |= ui
            .add(egui::DragValue::new(&mut cur_region.3).speed(1.0).range(1.0..=f32::MAX))
            .changed();
    });
    if changed && cur_region != old_region {
        commit_region(state, &id, old_region, cur_region);
    }

    ui.separator();

    // Walk-to point.
    ui.label("Walk-to:");
    let old_walk_to = cur_walk_to;
    let mut wt_changed = false;
    if let Some((mut wx, mut wy)) = cur_walk_to {
        let mut clear = false;
        ui.horizontal(|ui| {
            ui.label("x:");
            wt_changed |= ui.add(egui::DragValue::new(&mut wx).speed(1.0)).changed();
            ui.label("y:");
            wt_changed |= ui.add(egui::DragValue::new(&mut wy).speed(1.0)).changed();
            if ui.small_button("Clear").clicked() {
                clear = true;
                wt_changed = true;
            }
        });
        if clear {
            cur_walk_to = None;
        } else {
            cur_walk_to = Some((wx, wy));
        }
    } else if ui.small_button("Set walk-to").clicked() {
        cur_walk_to = Some((cur_region.0 + cur_region.2 / 2.0, cur_region.1 + cur_region.3));
        wt_changed = true;
    }
    if wt_changed && cur_walk_to != old_walk_to {
        commit_walk_to(state, &id, old_walk_to, cur_walk_to);
    }

    ui.separator();

    // Dialog ref (with drag-drop support for .toml in dialogs/).
    ui.horizontal(|ui| {
        ui.label("Dialog:");
        let old = cur_dialog_ref.clone();

        // Check for drag-drop.
        if let Some(dropped) = drop_target_field(ui, &state.drag_payload, |p| {
            p.ends_with(".toml") && p.contains("dialogs")
        }) {
            cur_dialog_ref = dropped;
            let old_opt = if old.is_empty() { None } else { Some(old.clone()) };
            let new_opt = Some(cur_dialog_ref.clone());
            if old_opt != new_opt {
                commit_optional_string_field(state, &id, "dialog_ref", &old_opt, &new_opt);
            }
        } else if ui.text_edit_singleline(&mut cur_dialog_ref).lost_focus() {
            let old_opt = if old.is_empty() { None } else { Some(old) };
            let new_opt = if cur_dialog_ref.is_empty() {
                None
            } else {
                Some(cur_dialog_ref.clone())
            };
            if old_opt != new_opt {
                commit_optional_string_field(state, &id, "dialog_ref", &old_opt, &new_opt);
            }
        }
    });

    // Pickup item (with drag-drop support for .toml in data/items/).
    ui.horizontal(|ui| {
        ui.label("Pickup:");
        let old = cur_pickup_item.clone();

        if let Some(dropped) = drop_target_field(ui, &state.drag_payload, |p| {
            p.ends_with(".toml") && p.contains("items")
        }) {
            cur_pickup_item = dropped;
            let old_opt = if old.is_empty() { None } else { Some(old.clone()) };
            let new_opt = Some(cur_pickup_item.clone());
            if old_opt != new_opt {
                commit_optional_string_field(state, &id, "pickup_item", &old_opt, &new_opt);
            }
        } else if ui.text_edit_singleline(&mut cur_pickup_item).lost_focus() {
            let old_opt = if old.is_empty() { None } else { Some(old) };
            let new_opt = if cur_pickup_item.is_empty() {
                None
            } else {
                Some(cur_pickup_item.clone())
            };
            if old_opt != new_opt {
                commit_optional_string_field(state, &id, "pickup_item", &old_opt, &new_opt);
            }
        }
    });

    // Script hooks (with drag-drop support for .py files).
    ui.horizontal(|ui| {
        ui.label("Script hooks:");
        let old = cur_script_hooks.clone();

        if let Some(dropped) = drop_target_field(ui, &state.drag_payload, |p| {
            p.ends_with(".py")
        }) {
            cur_script_hooks = dropped;
            let old_opt = if old.is_empty() { None } else { Some(old.clone()) };
            let new_opt = Some(cur_script_hooks.clone());
            if old_opt != new_opt {
                commit_optional_string_field(state, &id, "script_hooks", &old_opt, &new_opt);
            }
        } else if ui.text_edit_singleline(&mut cur_script_hooks).lost_focus() {
            let old_opt = if old.is_empty() { None } else { Some(old) };
            let new_opt = if cur_script_hooks.is_empty() {
                None
            } else {
                Some(cur_script_hooks.clone())
            };
            if old_opt != new_opt {
                commit_optional_string_field(state, &id, "script_hooks", &old_opt, &new_opt);
            }
        }
    });

    ui.separator();

    // Visible-when tags (comma-separated).
    ui.horizontal(|ui| {
        ui.label("Visible when:");
        let old = cur_visible_when.clone();
        if ui.text_edit_singleline(&mut cur_visible_when).lost_focus() && cur_visible_when != old {
            let old_vec: Vec<String> = parse_tag_list(&old);
            let new_vec: Vec<String> = parse_tag_list(&cur_visible_when);
            commit_string_vec(state, &id, "visible_when", old_vec, new_vec);
        }
    });

    // Interactable-when tags.
    ui.horizontal(|ui| {
        ui.label("Interact when:");
        let old = cur_interactable_when.clone();
        if ui.text_edit_singleline(&mut cur_interactable_when).lost_focus()
            && cur_interactable_when != old
        {
            let old_vec: Vec<String> = parse_tag_list(&old);
            let new_vec: Vec<String> = parse_tag_list(&cur_interactable_when);
            commit_string_vec(state, &id, "interactable_when", old_vec, new_vec);
        }
    });

    ui.separator();

    // Actions (key-value pairs).
    ui.label("Actions:");
    let mut new_actions = old_actions.clone();
    let mut actions_changed = false;
    let mut to_remove: Option<String> = None;

    let mut sorted_keys: Vec<String> = old_actions.keys().cloned().collect();
    sorted_keys.sort();

    for key in &sorted_keys {
        let val = new_actions.get(key).cloned().unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label(key);
            let mut v = val;
            if ui.text_edit_singleline(&mut v).lost_focus()
                && v != new_actions[key] {
                    new_actions.insert(key.clone(), v);
                    actions_changed = true;
                }
            if ui.small_button("x").clicked() {
                to_remove = Some(key.clone());
                actions_changed = true;
            }
        });
    }

    if let Some(k) = to_remove {
        new_actions.remove(&k);
    }

    ui.horizontal(|ui| {
        if ui.small_button("+ Action").clicked() {
            let key = format!("action_{}", old_actions.len());
            new_actions.insert(key, String::new());
            actions_changed = true;
        }
    });

    if actions_changed {
        commit_actions(state, &id, old_actions, new_actions);
    }
}

fn show_walkarea_inspector(ui: &mut egui::Ui, state: &mut EditorState, id: String) {
    let Some(room) = &state.current_room else {
        return;
    };
    let Some(wa) = room.walk_areas.iter().find(|w| w.id == id) else {
        ui.label("Walk area not found.");
        return;
    };

    let vertices = wa.polygon.clone();
    let area_index = room.walk_areas.iter().position(|w| w.id == id).unwrap();

    ui.label("Walk Area");
    ui.separator();

    // ID — use egui's persistent state so typing doesn't get overwritten each frame.
    let edit_id = ui.id().with("walkarea_id_edit");
    let actual_wa_id = wa.id.clone();
    let mut editing_id: String = ui.data_mut(|d| {
        d.get_temp::<String>(edit_id).unwrap_or_else(|| actual_wa_id.clone())
    });
    let mut id_commit: Option<(String, String)> = None; // (old_id, new_id)
    ui.horizontal(|ui| {
        ui.label("ID:");
        let response = ui.text_edit_singleline(&mut editing_id);
        ui.data_mut(|d| d.insert_temp(edit_id, editing_id.clone()));
        if response.lost_focus() {
            if editing_id != actual_wa_id && !editing_id.trim().is_empty() {
                id_commit = Some((actual_wa_id.clone(), editing_id.clone()));
            }
            ui.data_mut(|d| d.insert_temp(edit_id, editing_id.clone()));
        }
    });
    // Apply ID commit outside the closure to avoid borrow conflict.
    if let Some((old_id, new_id)) = id_commit {
        commit_string_field_wa(state, &id, "id", &old_id, &new_id);
        state.selected_entity = Some(SelectedEntity::WalkArea(new_id));
        // Refresh temp data
        let refreshed = state.current_room.as_ref()
            .and_then(|r| r.walk_areas.get(area_index))
            .map(|w| w.id.clone())
            .unwrap_or_default();
        ui.data_mut(|d| d.insert_temp(edit_id, refreshed));
    }

    ui.separator();
    ui.label("Vertices:");

    let mut vertex_action: Option<VertexAction> = None;

    for (i, &(vx, vy)) in vertices.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(format!("{}:", i));
            // Editable X and Y fields
            let mut x = vx;
            let mut y = vy;
            let x_changed = ui.add(egui::DragValue::new(&mut x).speed(1.0).prefix("x: ")).changed();
            let y_changed = ui.add(egui::DragValue::new(&mut y).speed(1.0).prefix("y: ")).changed();
            if x_changed || y_changed {
                // Direct mutation for drag responsiveness (undo on release handled elsewhere)
                if let Some(room) = &mut state.current_room {
                    if let Some(wa) = room.walk_areas.get_mut(area_index) {
                        if let Some(v) = wa.polygon.get_mut(i) {
                            *v = (x, y);
                            state.dirty = true;
                        }
                    }
                }
            }
            if ui.small_button("x").clicked() {
                vertex_action = Some(VertexAction::Delete(area_index, i, (vx, vy)));
            }
        });
    }

    if ui.small_button("+ Vertex").clicked() {
        // Add a vertex at the centroid or (0,0).
        let new_v = if vertices.is_empty() {
            (0.0, 0.0)
        } else {
            let cx = vertices.iter().map(|p| p.0).sum::<f32>() / vertices.len() as f32;
            let cy = vertices.iter().map(|p| p.1).sum::<f32>() / vertices.len() as f32;
            (cx, cy)
        };
        vertex_action = Some(VertexAction::Add(area_index, vertices.len(), new_v));
    }

    // Apply vertex action.
    if let Some(action) = vertex_action {
        let Some(room) = &mut state.current_room else {
            return;
        };
        match action {
            VertexAction::Delete(ai, vi, v) => {
                let cmd = EditCommand::DeleteWalkAreaVertex {
                    area_index: ai,
                    vertex_index: vi,
                    vertex: v,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.dirty = true;
            }
            VertexAction::Add(ai, vi, v) => {
                let cmd = EditCommand::AddWalkAreaVertex {
                    area_index: ai,
                    vertex_index: vi,
                    vertex: v,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.dirty = true;
            }
        }
    }
}

fn show_exit_inspector(ui: &mut egui::Ui, state: &mut EditorState, id: String) {
    let Some(room) = &state.current_room else {
        return;
    };
    let Some(e) = room.exits.iter().find(|e| e.id == id) else {
        ui.label("Exit not found.");
        return;
    };

    let mut cur_id = e.id.clone();
    let mut cur_target = e.target_room.clone();
    let mut cur_transition = e.transition.clone();
    let mut cur_region = e.region;



    ui.label("Exit");
    ui.separator();

    // ID.
    ui.horizontal(|ui| {
        ui.label("ID:");
        let old_id = cur_id.clone();
        if ui.text_edit_singleline(&mut cur_id).lost_focus() && cur_id != old_id {
            commit_string_field_exit(state, &id, "id", &old_id, &cur_id);
        }
    });

    // Target room.
    ui.horizontal(|ui| {
        ui.label("Target:");
        let old_target = cur_target.clone();
        if ui.text_edit_singleline(&mut cur_target).lost_focus() && cur_target != old_target {
            commit_string_field_exit(state, &id, "target_room", &old_target, &cur_target);
        }
    });

    // Transition.
    ui.horizontal(|ui| {
        ui.label("Transition:");
        let old_transition = cur_transition.clone();
        if ui.text_edit_singleline(&mut cur_transition).lost_focus()
            && cur_transition != old_transition
        {
            commit_string_field_exit(state, &id, "transition", &old_transition, &cur_transition);
        }
    });

    // Region.
    ui.separator();
    ui.label("Region:");
    let old_region = cur_region;
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label("x:");
        changed |= ui.add(egui::DragValue::new(&mut cur_region.0).speed(1.0)).changed();
        ui.label("y:");
        changed |= ui.add(egui::DragValue::new(&mut cur_region.1).speed(1.0)).changed();
    });
    ui.horizontal(|ui| {
        ui.label("w:");
        changed |= ui
            .add(egui::DragValue::new(&mut cur_region.2).speed(1.0).range(1.0..=f32::MAX))
            .changed();
        ui.label("h:");
        changed |= ui
            .add(egui::DragValue::new(&mut cur_region.3).speed(1.0).range(1.0..=f32::MAX))
            .changed();
    });
    if changed && cur_region != old_region {
        commit_exit_region(state, &id, old_region, cur_region);
    }
}

fn show_layer_inspector(ui: &mut egui::Ui, state: &mut EditorState, idx: usize) {
    let Some(room) = &state.current_room else {
        return;
    };
    let Some(l) = room.layers.get(idx) else {
        ui.label("Layer not found.");
        return;
    };

    let cur_image = l.image.clone();
    let mut cur_scroll = l.scroll_factor;
    let mut cur_depth = l.depth;



    ui.label(format!("Layer {}", idx));
    ui.separator();

    // Image (read-only display, accepts .png drag-drop).
    ui.horizontal(|ui| {
        ui.label("Image:");
        if let Some(dropped) = drop_target_field(ui, &state.drag_payload, |p| {
            p.ends_with(".png") || p.ends_with(".jpg") || p.ends_with(".webp")
        }) {
            // Update the layer image path.
            if let Some(room) = &mut state.current_room {
                if let Some(layer) = room.layers.get_mut(idx) {
                    let old_image = layer.image.clone();
                    layer.image = dropped;
                    log::info!("Layer {idx} image changed: {old_image} -> {}", layer.image);
                    state.dirty = true;
                }
            }
        } else {
            ui.label(&cur_image);
        }
    });

    // Scroll factor.
    let old_scroll = cur_scroll;
    ui.horizontal(|ui| {
        ui.label("Scroll:");
        ui.add(
            egui::Slider::new(&mut cur_scroll, 0.0..=2.0)
                .text("factor")
                .step_by(0.05),
        );
    });
    if cur_scroll != old_scroll {
        commit_float_field(
            state,
            SelectedEntity::Layer(idx),
            "scroll_factor",
            old_scroll,
            cur_scroll,
        );
    }

    // Depth.
    let old_depth = cur_depth;
    ui.horizontal(|ui| {
        ui.label("Depth:");
        ui.add(
            egui::Slider::new(&mut cur_depth, -100.0..=100.0)
                .text("z")
                .step_by(0.5),
        );
    });
    if cur_depth != old_depth {
        commit_float_field(
            state,
            SelectedEntity::Layer(idx),
            "depth",
            old_depth,
            cur_depth,
        );
    }
}

fn show_walkbehind_inspector(ui: &mut egui::Ui, state: &mut EditorState, image: String) {
    let Some(room) = &state.current_room else {
        return;
    };
    let Some(wb) = room.walkbehinds.iter().find(|w| w.image == image) else {
        ui.label("Walk-behind not found.");
        return;
    };

    let cur_image = wb.image.clone();
    let mut cur_pos = wb.position;
    let mut cur_baseline = wb.baseline_y;



    ui.label("Walk-behind");
    ui.separator();

    // Image (read-only).
    ui.horizontal(|ui| {
        ui.label("Image:");
        ui.label(&cur_image);
    });

    // Position.
    ui.label("Position:");
    let old_pos = cur_pos;
    let mut pos_changed = false;
    ui.horizontal(|ui| {
        ui.label("x:");
        pos_changed |= ui.add(egui::DragValue::new(&mut cur_pos.0).speed(1.0)).changed();
        ui.label("y:");
        pos_changed |= ui.add(egui::DragValue::new(&mut cur_pos.1).speed(1.0)).changed();
    });
    if pos_changed && cur_pos != old_pos {
        let entity = SelectedEntity::Walkbehind(image.clone());
        let Some(room) = &mut state.current_room else {
            return;
        };
        let cmd = EditCommand::MoveEntity {
            entity,
            old_pos,
            new_pos: cur_pos,
        };
        UndoHistory::apply(&mut state.undo_history, cmd, room);
        state.dirty = true;
    }

    // Baseline Y.
    let old_baseline = cur_baseline;
    ui.horizontal(|ui| {
        ui.label("Baseline Y:");
        ui.add(egui::Slider::new(&mut cur_baseline, 0.0..=1000.0).step_by(1.0));
    });
    if cur_baseline != old_baseline {
        commit_float_field(
            state,
            SelectedEntity::Walkbehind(image),
            "baseline_y",
            old_baseline,
            cur_baseline,
        );
    }
}

// --- Commit helpers ---

fn commit_string_field(
    state: &mut EditorState,
    entity_id: &str,
    field: &'static str,
    old: &str,
    new: &str,
) {
    let entity = SelectedEntity::Hotspot(entity_id.to_string());
    let cmd = EditCommand::ModifyStringField {
        entity,
        field,
        old_value: old.to_string(),
        new_value: new.to_string(),
    };
    let Some(room) = &mut state.current_room else {
        return;
    };
    UndoHistory::apply(&mut state.undo_history, cmd, room);
    state.dirty = true;
}

fn commit_string_field_wa(
    state: &mut EditorState,
    entity_id: &str,
    field: &'static str,
    old: &str,
    new: &str,
) {
    let entity = SelectedEntity::WalkArea(entity_id.to_string());
    let cmd = EditCommand::ModifyStringField {
        entity,
        field,
        old_value: old.to_string(),
        new_value: new.to_string(),
    };
    let Some(room) = &mut state.current_room else {
        return;
    };
    UndoHistory::apply(&mut state.undo_history, cmd, room);
    state.dirty = true;
}

fn commit_string_field_exit(
    state: &mut EditorState,
    entity_id: &str,
    field: &'static str,
    old: &str,
    new: &str,
) {
    let entity = SelectedEntity::Exit(entity_id.to_string());
    let cmd = EditCommand::ModifyStringField {
        entity,
        field,
        old_value: old.to_string(),
        new_value: new.to_string(),
    };
    let Some(room) = &mut state.current_room else {
        return;
    };
    UndoHistory::apply(&mut state.undo_history, cmd, room);
    state.dirty = true;
}

fn commit_region(
    state: &mut EditorState,
    entity_id: &str,
    old_region: (f32, f32, f32, f32),
    new_region: (f32, f32, f32, f32),
) {
    let entity = SelectedEntity::Hotspot(entity_id.to_string());
    let cmd = EditCommand::ModifyRegion {
        entity,
        old_region,
        new_region,
    };
    let Some(room) = &mut state.current_room else {
        return;
    };
    UndoHistory::apply(&mut state.undo_history, cmd, room);
    state.dirty = true;
}

fn commit_exit_region(
    state: &mut EditorState,
    entity_id: &str,
    old_region: (f32, f32, f32, f32),
    new_region: (f32, f32, f32, f32),
) {
    let entity = SelectedEntity::Exit(entity_id.to_string());
    let cmd = EditCommand::ModifyRegion {
        entity,
        old_region,
        new_region,
    };
    let Some(room) = &mut state.current_room else {
        return;
    };
    UndoHistory::apply(&mut state.undo_history, cmd, room);
    state.dirty = true;
}

fn commit_walk_to(
    state: &mut EditorState,
    entity_id: &str,
    old_value: Option<(f32, f32)>,
    new_value: Option<(f32, f32)>,
) {
    let entity = SelectedEntity::Hotspot(entity_id.to_string());
    let cmd = EditCommand::ModifyWalkTo {
        entity,
        old_value,
        new_value,
    };
    let Some(room) = &mut state.current_room else {
        return;
    };
    UndoHistory::apply(&mut state.undo_history, cmd, room);
    state.dirty = true;
}

fn commit_optional_string_field(
    state: &mut EditorState,
    entity_id: &str,
    field: &'static str,
    old_value: &Option<String>,
    new_value: &Option<String>,
) {
    let entity = SelectedEntity::Hotspot(entity_id.to_string());
    let cmd = EditCommand::ModifyOptionalStringField {
        entity,
        field,
        old_value: old_value.clone(),
        new_value: new_value.clone(),
    };
    let Some(room) = &mut state.current_room else {
        return;
    };
    UndoHistory::apply(&mut state.undo_history, cmd, room);
    state.dirty = true;
}

fn commit_string_vec(
    state: &mut EditorState,
    entity_id: &str,
    field: &'static str,
    old_value: Vec<String>,
    new_value: Vec<String>,
) {
    let entity = SelectedEntity::Hotspot(entity_id.to_string());
    let cmd = EditCommand::ModifyStringVec {
        entity,
        field,
        old_value,
        new_value,
    };
    let Some(room) = &mut state.current_room else {
        return;
    };
    UndoHistory::apply(&mut state.undo_history, cmd, room);
    state.dirty = true;
}

fn commit_actions(
    state: &mut EditorState,
    entity_id: &str,
    old_actions: std::collections::HashMap<String, String>,
    new_actions: std::collections::HashMap<String, String>,
) {
    let entity = SelectedEntity::Hotspot(entity_id.to_string());
    let cmd = EditCommand::ModifyActions {
        entity,
        old_actions,
        new_actions,
    };
    let Some(room) = &mut state.current_room else {
        return;
    };
    UndoHistory::apply(&mut state.undo_history, cmd, room);
    state.dirty = true;
}

fn commit_float_field(
    state: &mut EditorState,
    entity: SelectedEntity,
    field: &'static str,
    old_value: f32,
    new_value: f32,
) {
    let cmd = EditCommand::ModifyFloatField {
        entity,
        field,
        old_value,
        new_value,
    };
    let Some(room) = &mut state.current_room else {
        return;
    };
    UndoHistory::apply(&mut state.undo_history, cmd, room);
    state.dirty = true;
}

fn parse_tag_list(s: &str) -> Vec<String> {
    s.split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

enum VertexAction {
    Delete(usize, usize, (f32, f32)),
    Add(usize, usize, (f32, f32)),
}

/// Show a drop-target zone for a field. If a compatible drag payload is active and
/// the mouse is released over this zone, returns the dropped path.
/// Highlights the area when a compatible payload is hovering.
fn drop_target_field(
    ui: &mut egui::Ui,
    drag_payload: &Option<String>,
    is_compatible: impl Fn(&str) -> bool,
) -> Option<String> {
    let payload = match drag_payload {
        Some(p) if is_compatible(p) => p.clone(),
        _ => return None,
    };

    // Reserve a small interactive area for the drop target.
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 18.0),
        egui::Sense::hover(),
    );

    let is_hovering = response.hovered();

    // Draw highlight when a compatible payload is hovering.
    let bg_color = if is_hovering {
        egui::Color32::from_rgba_premultiplied(80, 140, 255, 60)
    } else {
        egui::Color32::from_rgba_premultiplied(80, 140, 255, 25)
    };
    ui.painter().rect_filled(rect, 2.0, bg_color);
    ui.painter().text(
        rect.left_center() + egui::vec2(4.0, 0.0),
        egui::Align2::LEFT_CENTER,
        format!("\u{2B07} Drop: {}", payload),
        egui::FontId::proportional(11.0),
        if is_hovering {
            egui::Color32::WHITE
        } else {
            egui::Color32::LIGHT_GRAY
        },
    );

    // Check for drop (pointer released while hovering).
    if is_hovering && ui.input(|i| i.pointer.any_released()) {
        return Some(payload);
    }

    None
}
