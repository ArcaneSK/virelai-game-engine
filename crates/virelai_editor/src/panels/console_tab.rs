//! Console/log output tab with command input.

use crate::state::EditorState;
use virelai_asset::catalog::AssetType;

/// Show the console tab UI: scrolling output area and command input at the bottom.
pub fn show_console_tab(ui: &mut egui::Ui, state: &mut EditorState) {
    // Output area (scrollable).
    let available = ui.available_height() - 28.0;
    egui::ScrollArea::vertical()
        .max_height(available.max(40.0))
        .stick_to_bottom(true)
        .show(ui, |ui| {
            for line in &state.console_output {
                ui.label(egui::RichText::new(line).monospace().size(12.0));
            }
        });

    ui.separator();

    // Input field at the bottom.
    let response = ui.horizontal(|ui| {
        ui.label(">");
        let te = egui::TextEdit::singleline(&mut state.console_input)
            .font(egui::TextStyle::Monospace)
            .desired_width(ui.available_width() - 60.0);
        let r = ui.add(te);
        if ui.button("Run").clicked() || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
            return true;
        }
        false
    });

    if response.inner {
        let input = state.console_input.trim().to_string();
        if !input.is_empty() {
            state.console_output.push(format!("> {input}"));
            execute_command(&input, state);
            state.console_input.clear();
        }
    }
}

/// Execute a console command and append output.
fn execute_command(input: &str, state: &mut EditorState) {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.is_empty() {
        return;
    }

    match parts[0] {
        "help" => {
            state.console_output.push("Available commands:".to_string());
            state.console_output.push("  help   - show this help".to_string());
            state.console_output.push("  clear  - clear console output".to_string());
            state.console_output.push("  rooms  - list available room files".to_string());
            state.console_output.push("  open <room_id> - load room by ID".to_string());
        }
        "clear" => {
            state.console_output.clear();
        }
        "rooms" => {
            let room_assets: Vec<&str> = state
                .asset_entries
                .iter()
                .filter(|e| e.asset_type == AssetType::Room)
                .map(|e| e.relative_path.as_str())
                .collect();
            if room_assets.is_empty() {
                state.console_output.push("No room files found.".to_string());
            } else {
                state.console_output.push(format!("Found {} room(s):", room_assets.len()));
                for path in room_assets {
                    state.console_output.push(format!("  {path}"));
                }
            }
        }
        "open" => {
            if parts.len() < 2 {
                state.console_output.push("Usage: open <room_id>".to_string());
            } else {
                let room_id = parts[1];
                // Find the room asset matching the ID.
                let room_entry = state
                    .asset_entries
                    .iter()
                    .find(|e| {
                        e.asset_type == AssetType::Room
                            && (e.relative_path.contains(room_id)
                                || e.path
                                    .file_stem()
                                    .and_then(|s| s.to_str())
                                    .map(|s| s == room_id)
                                    .unwrap_or(false))
                    })
                    .cloned();

                if let Some(entry) = room_entry {
                    match crate::io::load_room(&entry.path) {
                        Ok(room) => {
                            state.console_output.push(format!("Loaded room: {}", room.id));
                            state.current_room = Some(room);
                            state.current_room_path = Some(entry.path);
                            state.dirty = false;
                            state.selected_entity = None;
                            state.undo_history = crate::undo::UndoHistory::new();
                        }
                        Err(e) => {
                            state.console_output.push(format!("Error loading room: {e}"));
                        }
                    }
                } else {
                    state.console_output.push(format!("Room '{room_id}' not found. Use 'rooms' to list available rooms."));
                }
            }
        }
        _ => {
            state.console_output.push(format!("Unknown command: '{}'. Type 'help' for available commands.", parts[0]));
        }
    }
}
