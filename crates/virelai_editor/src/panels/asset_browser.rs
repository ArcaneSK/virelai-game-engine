//! Asset browser panel with folder tree (left) and file grid (right).

use std::path::{Path, PathBuf};

use crate::state::{EditorState, FolderNode};

/// Build a folder tree from the given root directory (recursive, directories only).
pub fn build_folder_tree(root: &Path) -> FolderNode {
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| root.to_string_lossy().to_string());

    let mut children = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().map(|ft| ft.is_dir()).unwrap_or(false))
            .map(|e| e.path())
            .collect();
        dirs.sort();
        for dir in dirs {
            children.push(build_folder_tree(&dir));
        }
    }

    FolderNode {
        name,
        path: root.to_path_buf(),
        children,
    }
}

/// Rebuild the cached folder tree from the project root.
pub fn rebuild_folder_cache(state: &mut EditorState) {
    if let Some(project_path) = &state.project_path {
        let tree = build_folder_tree(project_path);
        state.cached_folder_tree = Some(tree);
    }
}

/// Show the asset browser tab: two-pane layout with folder tree (left) and file grid (right).
pub fn show_asset_browser(ui: &mut egui::Ui, state: &mut EditorState) {
    // Build folder cache on first access if we have a project but no cache.
    if state.cached_folder_tree.is_none() && state.project_path.is_some() {
        rebuild_folder_cache(state);
    }

    let available = ui.available_size();
    let tree_width = (available.x * 0.3).clamp(120.0, 300.0);

    ui.horizontal(|ui| {
        // --- Left pane: folder tree ---
        ui.allocate_ui_with_layout(
            egui::vec2(tree_width, available.y),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_min_width(tree_width);
                egui::ScrollArea::vertical()
                    .id_salt("folder_tree_scroll")
                    .show(ui, |ui| {
                        if let Some(tree) = state.cached_folder_tree.clone() {
                            show_folder_node(ui, state, &tree);
                        } else {
                            ui.label("No project loaded.");
                        }
                    });
            },
        );

        ui.separator();

        // --- Right pane: file grid ---
        ui.vertical(|ui| {
            // Breadcrumb path.
            show_breadcrumbs(ui, state);
            ui.separator();

            // File listing for current folder.
            egui::ScrollArea::vertical()
                .id_salt("file_grid_scroll")
                .show(ui, |ui| {
                    show_file_grid(ui, state);
                });
        });
    });
}

/// Recursively show a folder node as a collapsing header.
fn show_folder_node(ui: &mut egui::Ui, state: &mut EditorState, node: &FolderNode) {
    let is_selected = state.current_folder == node.path;
    let is_expanded = state.folder_tree_expanded.contains(&node.path);
    let has_children = !node.children.is_empty();

    let id = ui.make_persistent_id(format!("folder_{}", node.path.display()));

    if has_children {
        let mut header_state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ui.ctx(),
            id,
            is_expanded,
        );

        let header_response = ui.horizontal(|ui| {
            let toggle = header_state.show_toggle_button(ui, egui::collapsing_header::paint_default_icon);
            let label = if is_selected {
                egui::RichText::new(format!("\u{1F4C1} {}", node.name)).strong()
            } else {
                egui::RichText::new(format!("\u{1F4C1} {}", node.name))
            };
            let resp = ui.selectable_label(is_selected, label);
            (resp, toggle)
        });

        let label_resp = header_response.inner.0;

        if label_resp.clicked() {
            state.current_folder = node.path.clone();
        }

        // Track expanded state.
        if header_state.is_open() {
            state.folder_tree_expanded.insert(node.path.clone());
        } else {
            state.folder_tree_expanded.remove(&node.path);
        }

        // Right-click context menu.
        label_resp.context_menu(|ui| {
            folder_context_menu(ui, state, &node.path);
        });

        header_state.show_body_unindented(ui, |ui| {
            ui.indent(id, |ui| {
                for child in &node.children {
                    show_folder_node(ui, state, child);
                }
            });
        });
    } else {
        // Leaf folder — no expander.
        let label = if is_selected {
            egui::RichText::new(format!("\u{1F4C1} {}", node.name)).strong()
        } else {
            egui::RichText::new(format!("\u{1F4C1} {}", node.name))
        };
        let resp = ui.selectable_label(is_selected, label);

        if resp.clicked() {
            state.current_folder = node.path.clone();
        }

        resp.context_menu(|ui| {
            folder_context_menu(ui, state, &node.path);
        });
    }
}

/// Context menu for right-clicking a folder.
fn folder_context_menu(ui: &mut egui::Ui, state: &mut EditorState, folder: &Path) {
    if ui.button("New Folder").clicked() {
        let new_dir = folder.join("new_folder");
        if !new_dir.exists() {
            if let Err(e) = std::fs::create_dir_all(&new_dir) {
                log::warn!("Failed to create folder: {e}");
            } else {
                log::info!("Created folder: {}", new_dir.display());
                rebuild_folder_cache(state);
            }
        }
        ui.close();
    }

    if ui.button("Delete (if empty)").clicked() {
        // Only delete if the folder is empty.
        match std::fs::read_dir(folder) {
            Ok(mut entries) => {
                if entries.next().is_none() {
                    if let Err(e) = std::fs::remove_dir(folder) {
                        log::warn!("Failed to delete folder: {e}");
                    } else {
                        log::info!("Deleted empty folder: {}", folder.display());
                        // Reset current_folder if it was the deleted one.
                        if state.current_folder == folder {
                            if let Some(parent) = folder.parent() {
                                state.current_folder = parent.to_path_buf();
                            }
                        }
                        rebuild_folder_cache(state);
                    }
                } else {
                    log::warn!("Cannot delete non-empty folder: {}", folder.display());
                }
            }
            Err(e) => {
                log::warn!("Cannot read folder: {e}");
            }
        }
        ui.close();
    }
}

/// Show breadcrumb navigation above the file grid.
fn show_breadcrumbs(ui: &mut egui::Ui, state: &mut EditorState) {
    let project_root = match &state.project_path {
        Some(p) => p.clone(),
        None => return,
    };
    let current = state.current_folder.clone();

    // Build the chain of ancestors from project root to current.
    let relative = current
        .strip_prefix(&project_root)
        .unwrap_or(Path::new(""));

    ui.horizontal(|ui| {
        // Root link.
        if ui.small_button("project").clicked() {
            state.current_folder = project_root.clone();
        }

        for (i, component) in relative.components().enumerate() {
            ui.label("/");
            let name = component.as_os_str().to_string_lossy().to_string();
            let partial: PathBuf = relative
                .components()
                .take(i + 1)
                .collect();
            let full_path = project_root.join(&partial);
            if ui.small_button(&name).clicked() {
                state.current_folder = full_path;
            }
        }
    });
}

/// Show the file grid for the current folder.
fn show_file_grid(ui: &mut egui::Ui, state: &mut EditorState) {
    let folder = state.current_folder.clone();
    if !folder.exists() || !folder.is_dir() {
        ui.label("Folder does not exist.");
        return;
    }

    let entries = match std::fs::read_dir(&folder) {
        Ok(e) => e,
        Err(err) => {
            ui.label(format!("Cannot read folder: {err}"));
            return;
        }
    };

    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|ft| ft.is_file()).unwrap_or(false))
        .map(|e| e.path())
        .collect();
    files.sort();

    if files.is_empty() {
        ui.label("(empty folder)");
        return;
    }

    let project_root = state.project_path.clone().unwrap_or_default();

    for file_path in &files {
        let filename = file_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let ext = file_path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();

        let icon = match ext.as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "bmp" => "\u{1F3A8} ",
            "ogg" | "wav" | "mp3" | "flac" => "\u{1F50A} ",
            "ron" | "toml" | "json" => "\u{1F4C4} ",
            "py" => "\u{1F40D} ",
            _ => "\u{1F4C4} ",
        };

        let label_text = format!("{icon}{filename}");
        let is_selected = state
            .selected_asset
            .as_deref()
            .map(|s| s == filename)
            .unwrap_or(false);

        let response = ui.selectable_label(is_selected, &label_text);

        // Single click: select.
        if response.clicked() {
            let rel = file_path
                .strip_prefix(&project_root)
                .unwrap_or(file_path)
                .to_string_lossy()
                .to_string();
            state.selected_asset = Some(rel);
        }

        // Double-click on .ron files: load room.
        if response.double_clicked() && ext == "ron" {
            match crate::io::load_room(file_path) {
                Ok(room) => {
                    state.current_room = Some(room);
                    state.current_room_path = Some(file_path.clone());
                    state.dirty = false;
                    state.selected_entity = None;
                    state.undo_history = crate::undo::UndoHistory::new();
                }
                Err(e) => {
                    log::error!("Failed to load room: {e}");
                }
            }
        }

        // Drag support (for Task 11).
        if response.drag_started() {
            let rel = file_path
                .strip_prefix(&project_root)
                .unwrap_or(file_path)
                .to_string_lossy()
                .to_string();
            state.drag_payload = Some(rel);
        }
    }

    // Show drag tooltip while dragging.
    if let Some(ref payload) = state.drag_payload {
        if ui.input(|i| i.pointer.any_down()) {
            let payload_label = format!("\u{1F4CE} {payload}");
            #[allow(deprecated)]
            egui::show_tooltip(
                ui.ctx(),
                egui::LayerId::new(egui::Order::Tooltip, ui.id().with("drag_tooltip")),
                ui.id().with("drag_tip_id"),
                |ui| {
                    ui.label(payload_label);
                },
            );
        }
    }

    // Clear drag on pointer release.
    if ui.input(|i| i.pointer.any_released()) {
        state.drag_payload = None;
    }
}
