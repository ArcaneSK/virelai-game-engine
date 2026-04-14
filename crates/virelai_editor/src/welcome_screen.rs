//! Welcome screen UI — shown when no project is open.
//!
//! Displays a two-column layout: "New Project" on the left and
//! "Recent Projects" on the right. Uses `egui::CentralPanel` so the
//! normal side-panels (scene tree, inspector, bottom tabs) are absent.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::state::EditorState;

/// Format a Unix-epoch-seconds timestamp as a human-readable relative string.
fn format_relative_time(epoch_secs_str: &str) -> String {
    let ts: u64 = match epoch_secs_str.parse() {
        Ok(v) => v,
        Err(_) => return epoch_secs_str.to_string(),
    };

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    if ts > now {
        return "just now".to_string();
    }

    let delta = now - ts;
    if delta < 60 {
        "just now".to_string()
    } else if delta < 3600 {
        let mins = delta / 60;
        format!("{mins} min ago")
    } else if delta < 86400 {
        "today".to_string()
    } else if delta < 172_800 {
        "yesterday".to_string()
    } else if delta < 604_800 {
        let days = delta / 86400;
        format!("{days} days ago")
    } else {
        // Fall back to a simple date-ish display.
        let days = delta / 86400;
        format!("{days} days ago")
    }
}

/// Render the welcome screen inside an `egui::CentralPanel`.
///
/// This should be called **instead of** the normal editor panels when
/// `state.editor_mode == EditorMode::Welcome`.
#[allow(deprecated)] // CentralPanel::show is the only API that takes &Context directly
pub fn show_welcome_screen(ctx: &egui::Context, state: &mut EditorState) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.heading("Virelai Adventure Engine");
            ui.add_space(20.0);
        });

        // Two-column layout using egui columns.
        ui.columns(2, |cols| {
            // ---- Left column: New Project ----
            cols[0].group(|ui| {
                ui.heading("New Project");
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label("Name:");
                    ui.text_edit_singleline(&mut state.new_project_name);
                });

                ui.horizontal(|ui| {
                    ui.label("Location:");
                    ui.text_edit_singleline(&mut state.new_project_path);
                });

                ui.add_space(8.0);

                let name_trimmed = state.new_project_name.trim().to_string();
                let path_trimmed = state.new_project_path.trim().to_string();
                let can_create = !name_trimmed.is_empty() && !path_trimmed.is_empty();

                if ui
                    .add_enabled(can_create, egui::Button::new("Create"))
                    .clicked()
                {
                    let parent = Path::new(&path_trimmed);
                    match virelai_project::scaffold::scaffold_project(&name_trimmed, parent) {
                        Ok(project_dir) => {
                            let project_toml = project_dir.join("project.toml");
                            // Add to recent projects and persist.
                            state
                                .recent_projects
                                .add(&name_trimmed, &project_toml.to_string_lossy());
                            let _ = state.recent_projects.save();
                            state.pending_open_project = Some(project_toml);
                        }
                        Err(e) => {
                            log::error!("Failed to scaffold project: {e}");
                        }
                    }
                }
            });

            // ---- Right column: Recent Projects ----
            cols[1].group(|ui| {
                ui.heading("Recent Projects");
                ui.add_space(8.0);

                let projects: Vec<_> = state.recent_projects.list().to_vec();

                if projects.is_empty() {
                    ui.label("No recent projects.");
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(400.0)
                        .show(ui, |ui| {
                            for project in &projects {
                                let path = Path::new(&project.path);
                                let exists = path.exists();
                                let time_str = format_relative_time(&project.last_opened);

                                ui.horizontal(|ui| {
                                    if exists {
                                        if ui
                                            .link(format!("{} — {}", project.name, time_str))
                                            .clicked()
                                        {
                                            state.pending_open_project =
                                                Some(PathBuf::from(&project.path));
                                        }
                                    } else {
                                        ui.add_enabled(
                                            false,
                                            egui::Label::new(format!(
                                                "{} (missing) — {}",
                                                project.name, time_str
                                            )),
                                        );
                                    }
                                });
                            }
                        });
                }

                ui.add_space(8.0);

                if ui.button("Open Other...").clicked() {
                    state.show_file_picker = true;
                }
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_relative_time_just_now() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert_eq!(format_relative_time(&now.to_string()), "just now");
    }

    #[test]
    fn format_relative_time_today() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let two_hours_ago = now - 7200;
        assert_eq!(format_relative_time(&two_hours_ago.to_string()), "today");
    }

    #[test]
    fn format_relative_time_yesterday() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let yesterday = now - 100_000;
        assert_eq!(
            format_relative_time(&yesterday.to_string()),
            "yesterday"
        );
    }

    #[test]
    fn format_relative_time_invalid_returns_as_is() {
        assert_eq!(format_relative_time("not-a-number"), "not-a-number");
    }
}
