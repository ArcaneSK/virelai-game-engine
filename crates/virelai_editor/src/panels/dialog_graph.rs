//! Dialog graph visualization panel.
//!
//! Loads dialog TOML files and displays them as a text-based node list
//! with indentation showing the flow (since full graph rendering would
//! require a graph layout library beyond Phase 7b scope).

use crate::state::EditorState;
use virelai_dialog::dialog::{DialogFile, NodeType};

/// Show the dialog graph tab: path input, load button, and text-based graph.
pub fn show_dialog_graph(ui: &mut egui::Ui, state: &mut EditorState) {
    ui.horizontal(|ui| {
        ui.label("Dialog file:");
        ui.text_edit_singleline(&mut state.dialog_graph_input);
        if ui.button("Load").clicked() {
            let path = state.dialog_graph_input.trim().to_string();
            if !path.is_empty() {
                match std::fs::read_to_string(&path) {
                    Ok(content) => match DialogFile::from_toml(&content) {
                        Ok(dialog) => {
                            state.dialog_graph_path = Some(path);
                            state.dialog_graph_file = Some(dialog);
                        }
                        Err(e) => {
                            log::error!("Failed to parse dialog: {e}");
                            state.dialog_graph_file = None;
                        }
                    },
                    Err(e) => {
                        log::error!("Failed to read file: {e}");
                        state.dialog_graph_file = None;
                    }
                }
            }
        }
    });

    ui.separator();

    // Display loaded dialog as text-based graph.
    let dialog = match &state.dialog_graph_file {
        Some(d) => d.clone(),
        None => {
            ui.label("No dialog loaded. Enter a path and click Load.");
            return;
        }
    };

    egui::ScrollArea::vertical().show(ui, |ui| {
        // Meta info.
        ui.label(
            egui::RichText::new(format!(
                "Character: {}  |  Nodes: {}",
                dialog.meta.character_id,
                dialog.nodes.len()
            ))
            .strong(),
        );

        if let Some(ref profile) = dialog.ai_profile {
            if !profile.personality.is_empty() {
                ui.label(format!("  AI personality: {}", profile.personality));
            }
        }

        if let Some(ref vp) = dialog.voice_profile {
            ui.label(
                egui::RichText::new(format!(
                    "  Voice: {}  (pitch: {:.1}, speed: {:.1})",
                    if vp.voice_id.is_empty() { "(none)" } else { &vp.voice_id },
                    vp.pitch,
                    vp.speed
                ))
                .color(egui::Color32::from_rgb(180, 140, 255)),
            );
        }

        ui.separator();

        // Node list with connections.
        for node in &dialog.nodes {
            let type_label = match node.node_type {
                NodeType::Say => "SAY",
                NodeType::Choice => "CHOICE",
                NodeType::Ai => "AI",
            };

            let text_preview = node
                .text
                .as_deref()
                .unwrap_or("")
                .chars()
                .take(60)
                .collect::<String>();

            // Node header.
            ui.horizontal(|ui| {
                let color = match node.node_type {
                    NodeType::Say => egui::Color32::from_rgb(100, 200, 100),
                    NodeType::Choice => egui::Color32::from_rgb(200, 200, 100),
                    NodeType::Ai => egui::Color32::from_rgb(100, 150, 255),
                };
                ui.colored_label(
                    color,
                    egui::RichText::new(format!("[{type_label}] {}", node.id)).monospace(),
                );
            });

            // Text preview.
            if !text_preview.is_empty() {
                ui.label(
                    egui::RichText::new(format!("    \"{text_preview}\""))
                        .monospace()
                        .weak(),
                );
            }

            // Connections.
            if let Some(ref next) = node.next {
                ui.label(
                    egui::RichText::new(format!("    -> {next}"))
                        .monospace()
                        .color(egui::Color32::LIGHT_GRAY),
                );
            }

            // Choices with their targets.
            for choice in &node.choices {
                let req = if choice.requires.is_empty() {
                    String::new()
                } else {
                    format!(" (requires: {})", choice.requires.join(", "))
                };
                let preview: String = choice.text.chars().take(40).collect();
                ui.label(
                    egui::RichText::new(format!(
                        "    [{}] \"{}\" -> {}{}",
                        "opt", preview, choice.next, req
                    ))
                    .monospace()
                    .color(egui::Color32::from_rgb(200, 200, 100)),
                );
            }

            // Voice file reference.
            if let Some(ref vf) = node.voice_file {
                ui.label(
                    egui::RichText::new(format!("    voice_file: {vf}"))
                        .monospace()
                        .color(egui::Color32::from_rgb(180, 140, 255)),
                );
            }

            // Flags set by this node.
            if !node.sets.is_empty() {
                ui.label(
                    egui::RichText::new(format!("    sets: {}", node.sets.join(", ")))
                        .monospace()
                        .weak(),
                );
            }
        }
    });
}
