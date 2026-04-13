//! Scripts tab — lists Python script files from the asset catalog.

use virelai_asset::catalog::AssetType;

use crate::state::EditorState;

/// Draw the scripts tab in the bottom panel.
pub fn show_scripts_tab(ui: &mut egui::Ui, state: &mut EditorState) {
    ui.heading("Scripts");
    ui.separator();

    let script_entries: Vec<_> = state
        .asset_entries
        .iter()
        .filter(|e| e.asset_type == AssetType::Script)
        .collect();

    if script_entries.is_empty() {
        ui.label("No script files found. Place .py files in the scripts/ directory.");
        return;
    }

    ui.label(format!("{} script(s) found:", script_entries.len()));
    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        for entry in &script_entries {
            ui.horizontal(|ui| {
                ui.label(&entry.relative_path);
                ui.label("(handlers: ?)");
                if ui.small_button("Edit in IDE").clicked() {
                    open_in_editor(&entry.path.to_string_lossy());
                }
            });
        }
    });
}

/// Open a file in the system default editor / IDE.
fn open_in_editor(path: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", path])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}
