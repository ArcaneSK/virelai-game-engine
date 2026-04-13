//! Asset browser panel for browsing project assets.

use crate::state::EditorState;
use virelai_asset::catalog::AssetType;

/// Show the asset browser tab: filter buttons + scrollable asset list.
pub fn show_asset_browser(ui: &mut egui::Ui, state: &mut EditorState) {
    // Filter buttons.
    ui.horizontal(|ui| {
        ui.label("Filter:");
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::Room, "Room");
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::Dialog, "Dialog");
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::Item, "Item");
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::Texture, "Texture");
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::Audio, "Audio");
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::Plugin, "Plugin");
        ui.selectable_value(&mut state.asset_browser_filter, AssetType::LocaleTable, "Locale");
    });

    ui.separator();

    // Filtered asset list.
    let filtered: Vec<(usize, &str)> = state
        .asset_entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.asset_type == state.asset_browser_filter)
        .map(|(i, e)| (i, e.relative_path.as_str()))
        .collect();

    if filtered.is_empty() {
        ui.label("No assets found for this type.");
        return;
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        for (idx, rel_path) in &filtered {
            let is_selected = state
                .selected_asset
                .as_deref()
                .map(|s| s == *rel_path)
                .unwrap_or(false);

            let response = ui.selectable_label(is_selected, *rel_path);

            // Single click: select asset.
            if response.clicked() {
                state.selected_asset = Some(rel_path.to_string());
            }

            // Double-click on a room: open it.
            if response.double_clicked() && state.asset_browser_filter == AssetType::Room {
                let entry = state.asset_entries[*idx].clone();
                match crate::io::load_room(&entry.path) {
                    Ok(room) => {
                        state.current_room = Some(room);
                        state.current_room_path = Some(entry.path);
                        state.dirty = false;
                        state.selected_entity = None;
                        state.undo_history = crate::undo::UndoHistory::new();
                    }
                    Err(e) => {
                        log::error!("Failed to load room: {e}");
                    }
                }
            }
        }
    });
}
