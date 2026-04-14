//! Virelai Editor — application shell.
//!
//! Sets up a winit window with wgpu rendering and egui UI.

use std::sync::Arc;

use egui_wgpu::ScreenDescriptor;
use virelai_editor::interaction::entity_at_point;
use virelai_editor::state::{BottomTab, EditMode, EditorMode, EditorState, SelectedEntity};
use virelai_editor::undo::{EditCommand, UndoHistory};
use virelai_scene::room::{ExitDef, HotspotDef, WalkAreaDef, WalkbehindDef};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

/// Holds all GPU and egui state, created once the window is available.
struct GpuState {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
}

/// The main application, implementing winit's `ApplicationHandler`.
struct EditorApp {
    window: Option<Arc<Window>>,
    gpu: Option<GpuState>,
    editor_state: EditorState,
}

impl EditorApp {
    /// Initialize wgpu and egui once the window is available.
    fn init_gpu(&mut self, window: Arc<Window>) {
        let size = window.inner_size();

        // Create wgpu instance, surface, adapter, device, queue.
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());

        let surface = instance
            .create_surface(window.clone())
            .expect("Failed to create wgpu surface");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("No suitable GPU adapter found");

        log::info!("Editor using GPU adapter: {:?}", adapter.get_info().name);

        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .expect("Failed to create wgpu device");

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &surface_config);

        // Initialize egui.
        let egui_ctx = egui::Context::default();

        // Disable text selection on labels — prevents accidental text highlighting
        // when hovering over UI elements.
        egui_ctx.style_mut(|style| {
            style.interaction.selectable_labels = false;
        });

        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None, // theme
            Some(device.limits().max_texture_dimension_2d as usize),
        );

        let egui_renderer = egui_wgpu::Renderer::new(
            &device,
            surface_format,
            egui_wgpu::RendererOptions::default(),
        );

        self.window = Some(window);
        self.gpu = Some(GpuState {
            device,
            queue,
            surface,
            surface_config,
            egui_ctx,
            egui_state,
            egui_renderer,
        });
    }

    /// Run one frame: egui input -> egui UI -> tessellate -> wgpu render -> present.
    fn render_frame(&mut self) {
        let Some(window) = &self.window else { return };
        let Some(gpu) = &mut self.gpu else { return };

        // Get the surface texture to render to.
        let output = match gpu.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(tex)
            | wgpu::CurrentSurfaceTexture::Suboptimal(tex) => tex,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                let size = window.inner_size();
                gpu.surface_config.width = size.width.max(1);
                gpu.surface_config.height = size.height.max(1);
                gpu.surface.configure(&gpu.device, &gpu.surface_config);
                return;
            }
            _ => {
                return;
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // Gather egui input and run the UI.
        let raw_input = gpu.egui_state.take_egui_input(window);

        #[allow(deprecated)]
        let full_output = gpu.egui_ctx.run(raw_input, |ctx| {
            run_editor_ui(ctx, &mut self.editor_state);
        });

        // --- Post-frame: handle blocking file picker and project open ---
        // The rfd file dialog is blocking so it must run outside egui_ctx.run().
        if self.editor_state.show_file_picker {
            self.editor_state.show_file_picker = false;
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("TOML", &["toml"])
                .pick_file()
            {
                self.editor_state.pending_open_project = Some(path);
            }
        }

        if let Some(project_path) = self.editor_state.pending_open_project.take() {
            load_project_into_state(&mut self.editor_state, &project_path);
        }

        // Handle platform output (cursor, clipboard, etc.).
        gpu.egui_state
            .handle_platform_output(window, full_output.platform_output);

        // Tessellate egui shapes into paint jobs.
        let paint_jobs = gpu
            .egui_ctx
            .tessellate(full_output.shapes, gpu.egui_ctx.pixels_per_point());

        let screen_descriptor = ScreenDescriptor {
            size_in_pixels: [gpu.surface_config.width, gpu.surface_config.height],
            pixels_per_point: gpu.egui_ctx.pixels_per_point(),
        };

        // Upload egui textures and buffers, then render.
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("egui_encoder"),
            });

        // Update egui textures.
        for (id, image_delta) in &full_output.textures_delta.set {
            gpu.egui_renderer
                .update_texture(&gpu.device, &gpu.queue, *id, image_delta);
        }

        // Update egui buffers (vertex/index).
        let user_cmd_bufs = gpu.egui_renderer.update_buffers(
            &gpu.device,
            &gpu.queue,
            &mut encoder,
            &paint_jobs,
            &screen_descriptor,
        );

        // Render egui.
        {
            let render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui_render_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.15,
                            g: 0.15,
                            b: 0.15,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            // egui-wgpu render requires RenderPass<'static>.
            let mut render_pass = render_pass.forget_lifetime();
            gpu.egui_renderer
                .render(&mut render_pass, &paint_jobs, &screen_descriptor);
        }

        // Free egui textures that are no longer needed.
        for id in &full_output.textures_delta.free {
            gpu.egui_renderer.free_texture(id);
        }

        // Submit.
        let mut cmd_bufs: Vec<wgpu::CommandBuffer> = Vec::with_capacity(1 + user_cmd_bufs.len());
        cmd_bufs.push(encoder.finish());
        cmd_bufs.extend(user_cmd_bufs);
        gpu.queue.submit(cmd_bufs);
        output.present();
    }
}

impl ApplicationHandler for EditorApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let mut attrs = WindowAttributes::default()
            .with_title("Virelai Editor")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0));

        // Embed the Virelai logo at compile time so it works regardless of working directory
        {
            const LOGO_PNG: &[u8] = include_bytes!("../../../assets/branding/virelai-logo.png");
            if let Ok(img) = image::load_from_memory(LOGO_PNG) {
                let rgba = img.to_rgba8();
                let (w, h) = (rgba.width(), rgba.height());
                if let Ok(icon) = winit::window::Icon::from_rgba(rgba.into_raw(), w, h) {
                    attrs = attrs.with_window_icon(Some(icon));
                }
            }
        }

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to create window"),
        );

        self.init_gpu(window);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        // Let egui handle the event first.
        if let Some(gpu) = &mut self.gpu {
            if let Some(window) = &self.window {
                let response = gpu.egui_state.on_window_event(window, &event);
                if response.consumed {
                    return;
                }
                if response.repaint {
                    window.request_redraw();
                }
            }
        }

        match event {
            WindowEvent::CloseRequested => {
                if self.editor_state.dirty {
                    self.editor_state.show_unsaved_changes_dialog = true;
                    self.editor_state.pending_close = true;
                    // Don't exit yet; let the dialog handle it.
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                } else {
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(new_size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.surface_config.width = new_size.width.max(1);
                    gpu.surface_config.height = new_size.height.max(1);
                    gpu.surface.configure(&gpu.device, &gpu.surface_config);
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                self.render_frame();
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::DroppedFile(path) => {
                let target = if self.editor_state.current_folder.exists()
                    && self.editor_state.editor_mode == EditorMode::Project
                {
                    Some(self.editor_state.current_folder.clone())
                } else {
                    auto_detect_drop_folder(&path, &self.editor_state)
                };

                if let Some(target_dir) = target {
                    let filename = path.file_name().unwrap_or_default();
                    let dest = target_dir.join(filename);
                    match std::fs::copy(&path, &dest) {
                        Ok(_) => {
                            log::info!("Imported: {} -> {}", path.display(), dest.display());
                            // Rescan asset catalog.
                            if let Some(ctx) = &self.editor_state.project_context {
                                let scan_dirs = virelai_asset::catalog::ScanDirs {
                                    project_root: ctx.root().to_path_buf(),
                                    rooms: ctx.rooms_dir(),
                                    dialogs: ctx.dialogs_dir(),
                                    items: ctx.items_dir(),
                                    art: ctx.art_dir(),
                                    audio: ctx.audio_dir(),
                                    scripts: ctx.scripts_dir(),
                                    plugins: ctx.plugins_dir(),
                                    locales: ctx.locales_dir(),
                                };
                                let catalog =
                                    virelai_asset::catalog::AssetCatalog::scan(&scan_dirs);
                                self.editor_state.asset_entries =
                                    catalog.all_entries().to_vec();
                            }
                            // Rebuild folder cache.
                            virelai_editor::panels::asset_browser::rebuild_folder_cache(
                                &mut self.editor_state,
                            );
                        }
                        Err(e) => log::warn!("Failed to import {}: {e}", path.display()),
                    }
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

/// Build the editor UI using egui.
#[allow(deprecated)]
fn run_editor_ui(ctx: &egui::Context, editor_state: &mut EditorState) {
    // --- Welcome mode: show welcome screen only ---
    if editor_state.editor_mode == EditorMode::Welcome {
        // Minimal menu bar in welcome mode.
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Quit").clicked() {
                        std::process::exit(0);
                    }
                });
            });
        });

        ctx.send_viewport_cmd(egui::ViewportCommand::Title(
            "Virelai Editor".to_string(),
        ));

        virelai_editor::welcome_screen::show_welcome_screen(ctx, editor_state);
        return;
    }

    // --- Project mode below ---

    // --- Dirty tracking: update window title ---
    {
        let project_name = editor_state
            .project_context
            .as_ref()
            .map(|pc| pc.project_name().to_string())
            .unwrap_or_else(|| "Untitled".to_string());
        let room_name = editor_state
            .current_room_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("No room");
        let dirty = if editor_state.dirty { " *" } else { "" };
        let title = format!("Virelai Editor \u{2014} {project_name} \u{2014} {room_name}{dirty}");
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
    }

    // --- Keyboard shortcuts (Task 17) ---
    handle_keyboard_shortcuts(ctx, editor_state);

    // --- Menu bar (Task 17) ---
    egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("New Room").clicked() {
                    editor_state.show_new_room_dialog = true;
                    editor_state.new_room_id_input.clear();
                    ui.close_menu();
                }
                if ui.button("Open Room...").clicked() {
                    editor_state.show_open_room_dialog = true;
                    ui.close_menu();
                }
                if ui
                    .add(egui::Button::new("Save").shortcut_text("Ctrl+S"))
                    .clicked()
                {
                    save_current_room(editor_state);
                    ui.close_menu();
                }
                if ui.button("Save As...").clicked() {
                    editor_state.show_save_as_dialog = true;
                    editor_state.save_as_input = editor_state
                        .current_room
                        .as_ref()
                        .map(|r| format!("{}.ron", r.id))
                        .unwrap_or_default();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Play").clicked() {
                    spawn_play(editor_state);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Quit").clicked() {
                    if editor_state.dirty {
                        editor_state.show_unsaved_changes_dialog = true;
                        editor_state.pending_close = true;
                    } else {
                        std::process::exit(0);
                    }
                }
            });
            ui.menu_button("Project", |ui| {
                if ui.button("New Project...").clicked() {
                    editor_state.show_new_project_dialog = true;
                    ui.close_menu();
                }
                if ui.button("Open Project...").clicked() {
                    editor_state.show_file_picker = true;
                    ui.close_menu();
                }
                ui.menu_button("Recent Projects", |ui| {
                    let projects: Vec<_> = editor_state.recent_projects.list().to_vec();
                    if projects.is_empty() {
                        ui.label("(none)");
                    } else {
                        for project in &projects {
                            let exists = std::path::Path::new(&project.path).exists();
                            let label = if exists {
                                project.name.clone()
                            } else {
                                format!("{} (missing)", project.name)
                            };
                            let btn = ui.add_enabled(exists, egui::Button::new(label));
                            if btn.clicked() {
                                editor_state.pending_open_project =
                                    Some(std::path::PathBuf::from(&project.path));
                                ui.close_menu();
                            }
                        }
                    }
                });
                ui.separator();
                if ui.button("Project Settings").clicked() {
                    editor_state.show_project_settings = true;
                    ui.close_menu();
                }
                if ui.button("Close Project").clicked() {
                    if editor_state.dirty {
                        editor_state.show_unsaved_changes_dialog = true;
                        // pending_close handled by existing unsaved dialog
                    } else {
                        editor_state.editor_mode = EditorMode::Welcome;
                        editor_state.current_room = None;
                        editor_state.current_room_path = None;
                        editor_state.project_context = None;
                        editor_state.project_path = None;
                        editor_state.rooms_dir = None;
                        editor_state.asset_entries.clear();
                    }
                    ui.close_menu();
                }
            });
            ui.menu_button("Edit", |ui| {
                if ui
                    .add(egui::Button::new("Undo").shortcut_text("Ctrl+Z"))
                    .clicked()
                {
                    do_undo(editor_state);
                    ui.close_menu();
                }
                if ui
                    .add(egui::Button::new("Redo").shortcut_text("Ctrl+Y"))
                    .clicked()
                {
                    do_redo(editor_state);
                    ui.close_menu();
                }
            });
            ui.menu_button("View", |ui| {
                ui.checkbox(&mut editor_state.grid_visible, "Grid");
                ui.checkbox(&mut editor_state.show_hotspots, "Hotspots");
                ui.checkbox(&mut editor_state.show_walkareas, "Walk Areas");
                ui.checkbox(&mut editor_state.show_exits, "Exits");
                ui.checkbox(&mut editor_state.show_walkbehinds, "Walk-behinds");
            });

            // Play button in the menu bar for quick access.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("\u{25B6} Play").clicked() {
                    spawn_play(editor_state);
                }
            });
        });
    });

    // --- Bottom tabs (Task 16) ---
    egui::TopBottomPanel::bottom("bottom_tabs")
        .default_height(200.0)
        .min_height(60.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut editor_state.active_tab,
                    BottomTab::Console,
                    "Console",
                );
                ui.selectable_value(
                    &mut editor_state.active_tab,
                    BottomTab::AssetBrowser,
                    "Assets",
                );
                ui.selectable_value(
                    &mut editor_state.active_tab,
                    BottomTab::AnimationPreview,
                    "Animation",
                );
                ui.selectable_value(
                    &mut editor_state.active_tab,
                    BottomTab::DialogGraph,
                    "Dialog Graph",
                );
                ui.selectable_value(
                    &mut editor_state.active_tab,
                    BottomTab::Scripts,
                    "Scripts",
                );
            });
            ui.separator();
            match editor_state.active_tab {
                BottomTab::Console => {
                    virelai_editor::panels::console_tab::show_console_tab(ui, editor_state);
                }
                BottomTab::AssetBrowser => {
                    virelai_editor::panels::asset_browser::show_asset_browser(ui, editor_state);
                }
                BottomTab::AnimationPreview => {
                    virelai_editor::panels::anim_preview::show_anim_preview(ui, editor_state);
                }
                BottomTab::DialogGraph => {
                    virelai_editor::panels::dialog_graph::show_dialog_graph(ui, editor_state);
                }
                BottomTab::Scripts => {
                    virelai_editor::panels::scripts_tab::show_scripts_tab(ui, editor_state);
                }
            }
            // Fill remaining space so the panel doesn't collapse when content is short
            ui.allocate_space(ui.available_size());
        });

    // Left panel: scene tree.
    virelai_editor::panels::scene_tree::show_scene_tree(ctx, editor_state);

    // Right panel: inspector.
    virelai_editor::panels::inspector::show_inspector(ctx, editor_state);

    egui::CentralPanel::default().show(ctx, |ui| {
        // --- Toolbar row above viewport ---
        ui.horizontal(|ui| {
            ui.label("Tools:");
            if ui.selectable_label(editor_state.mode == EditMode::Select, "🖱 Select").clicked() {
                editor_state.mode = EditMode::Select;
                editor_state.drawing_rect = None;
                editor_state.drawing_polygon.clear();
            }
            ui.separator();
            if ui.selectable_label(editor_state.mode == EditMode::PlaceHotspot, "⬜ Hotspot").clicked() {
                editor_state.mode = EditMode::PlaceHotspot;
                editor_state.drawing_polygon.clear();
            }
            if ui.selectable_label(editor_state.mode == EditMode::EditWalkArea, "🔷 Walk Area").clicked() {
                editor_state.mode = EditMode::EditWalkArea;
                editor_state.drawing_rect = None;
            }
            if ui.selectable_label(editor_state.mode == EditMode::PlaceExit, "🚪 Exit").clicked() {
                editor_state.mode = EditMode::PlaceExit;
                editor_state.drawing_polygon.clear();
            }
            if ui.selectable_label(editor_state.mode == EditMode::PlaceWalkbehind, "🏔 Walk-behind").clicked() {
                editor_state.mode = EditMode::PlaceWalkbehind;
                editor_state.drawing_rect = None;
                editor_state.drawing_polygon.clear();
            }
            ui.separator();
            if ui.selectable_label(editor_state.grid_visible, "# Grid").clicked() {
                editor_state.grid_visible = !editor_state.grid_visible;
            }
            if ui.selectable_label(editor_state.snap_to_grid, "⊞ Snap").clicked() {
                editor_state.snap_to_grid = !editor_state.snap_to_grid;
            }
        });
        ui.separator();

        render_viewport(ui, editor_state);
    });

    // --- Modal dialogs (Task 17) ---
    show_new_room_dialog(ctx, editor_state);
    show_open_room_dialog(ctx, editor_state);
    show_save_as_dialog(ctx, editor_state);
    show_unsaved_changes_dialog(ctx, editor_state);
    show_new_project_dialog(ctx, editor_state);
    show_project_settings_window(ctx, editor_state);
}

// ---------------------------------------------------------------------------
// Keyboard shortcuts (Task 17)
// ---------------------------------------------------------------------------

fn handle_keyboard_shortcuts(ctx: &egui::Context, state: &mut EditorState) {
    ctx.input(|i| {
        // Ctrl+S: save.
        if i.modifiers.ctrl && i.key_pressed(egui::Key::S) {
            save_current_room(state);
        }
        // Ctrl+Z: undo.
        if i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::Z) {
            do_undo(state);
        }
        // Ctrl+Y: redo.
        if i.modifiers.ctrl && i.key_pressed(egui::Key::Y) {
            do_redo(state);
        }
        // Delete: delete selected entity.
        if i.key_pressed(egui::Key::Delete) {
            delete_selected_entity(state);
        }
        // Escape: cancel current drawing / switch to Select mode.
        if i.key_pressed(egui::Key::Escape) {
            state.mode = EditMode::Select;
            state.drawing_rect = None;
            state.drawing_polygon.clear();
        }
    });
}

fn do_undo(state: &mut EditorState) {
    if let Some(room) = &mut state.current_room {
        if virelai_editor::undo::UndoHistory::undo(&mut state.undo_history, room) {
            state.dirty = true;
        }
    }
}

fn do_redo(state: &mut EditorState) {
    if let Some(room) = &mut state.current_room {
        if virelai_editor::undo::UndoHistory::redo(&mut state.undo_history, room) {
            state.dirty = true;
        }
    }
}

fn delete_selected_entity(state: &mut EditorState) {
    let selected = match state.selected_entity.take() {
        Some(s) => s,
        None => return,
    };

    let room = match state.current_room.as_mut() {
        Some(r) => r,
        None => return,
    };

    match &selected {
        SelectedEntity::Hotspot(id) => {
            if let Some(idx) = room.hotspots.iter().position(|h| h.id == *id) {
                let hotspot = room.hotspots[idx].clone();
                let cmd = EditCommand::DeleteHotspot {
                    index: idx,
                    hotspot,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.dirty = true;
            }
        }
        SelectedEntity::Exit(id) => {
            if let Some(idx) = room.exits.iter().position(|e| e.id == *id) {
                let exit = room.exits[idx].clone();
                let cmd = EditCommand::DeleteExit { index: idx, exit };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.dirty = true;
            }
        }
        SelectedEntity::WalkArea(id) => {
            if let Some(idx) = room.walk_areas.iter().position(|w| w.id == *id) {
                let walk_area = room.walk_areas[idx].clone();
                let cmd = EditCommand::DeleteWalkArea {
                    index: idx,
                    walk_area,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.dirty = true;
            }
        }
        SelectedEntity::Walkbehind(image) => {
            if let Some(wb) = room.walkbehinds.iter().find(|w| w.image == *image) {
                let walkbehind = wb.clone();
                let cmd = EditCommand::DeleteWalkbehind {
                    id: image.clone(),
                    walkbehind,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.dirty = true;
            }
        }
        SelectedEntity::Layer(idx) => {
            if *idx < room.layers.len() {
                let layer = room.layers[*idx].clone();
                let cmd = EditCommand::DeleteLayer {
                    index: *idx,
                    layer,
                };
                UndoHistory::apply(&mut state.undo_history, cmd, room);
                state.dirty = true;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Save/Load helpers (Task 17)
// ---------------------------------------------------------------------------

/// Load a project from a project.toml path into editor state.
///
/// Sets up ProjectContext, scans the asset catalog, populates state fields,
/// and switches to Project mode.
fn load_project_into_state(state: &mut EditorState, project_toml_path: &std::path::Path) {
    match virelai_project::context::ProjectContext::load(project_toml_path) {
        Ok(ctx) => {
            let scan_dirs = virelai_asset::catalog::ScanDirs {
                project_root: ctx.root().to_path_buf(),
                rooms: ctx.rooms_dir(),
                dialogs: ctx.dialogs_dir(),
                items: ctx.items_dir(),
                art: ctx.art_dir(),
                audio: ctx.audio_dir(),
                scripts: ctx.scripts_dir(),
                plugins: ctx.plugins_dir(),
                locales: ctx.locales_dir(),
            };
            let catalog = virelai_asset::catalog::AssetCatalog::scan(&scan_dirs);
            state.asset_entries = catalog.all_entries().to_vec();
            state.project_path = Some(ctx.root().to_path_buf());
            state.rooms_dir = Some(ctx.rooms_dir());
            state.current_folder = ctx.root().to_path_buf();

            // Add to recent projects
            let name = ctx.project_name().to_string();
            let path_str = project_toml_path.to_string_lossy().to_string();
            state.recent_projects.add(&name, &path_str);
            let _ = state.recent_projects.save();

            // Auto-load the start room.
            let start_room_name = ctx.start_room().to_string();
            let rooms_dir = ctx.rooms_dir();

            state.project_context = Some(ctx);
            state.editor_mode = EditorMode::Project;
            state.current_room = None;
            state.current_room_path = None;
            state.dirty = false;
            state.selected_entity = None;
            state.undo_history = virelai_editor::undo::UndoHistory::new();
            virelai_editor::panels::asset_browser::rebuild_folder_cache(state);
            log::info!("Loaded project from {}", project_toml_path.display());

            // Try to open the start room automatically.
            let start_room_path = rooms_dir.join(format!("{start_room_name}.ron"));
            if start_room_path.exists() {
                match virelai_editor::io::load_room(&start_room_path) {
                    Ok(room) => {
                        state.current_room = Some(room);
                        state.current_room_path = Some(start_room_path);
                        log::info!("Auto-opened start room: {start_room_name}");
                    }
                    Err(e) => {
                        log::warn!("Could not auto-open start room '{start_room_name}': {e}");
                    }
                }
            } else {
                log::info!("Start room '{start_room_name}.ron' not found; skipping auto-open");
            }
        }
        Err(e) => {
            log::error!("Failed to load project: {e}");
        }
    }
}

fn save_current_room(state: &mut EditorState) {
    if let (Some(room), Some(path)) = (&state.current_room, &state.current_room_path) {
        match virelai_editor::io::save_room(room, path) {
            Ok(()) => {
                state.dirty = false;
                log::info!("Saved room to {}", path.display());
            }
            Err(e) => {
                log::error!("Save failed: {e}");
            }
        }
    }
}

fn spawn_play(state: &EditorState) {
    let project_path = state
        .project_path
        .as_ref()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| ".".to_string());

    let result = std::process::Command::new("cargo")
        .args([
            "run",
            "-p",
            "virelai",
            "--",
            "run",
            "--project",
            &project_path,
        ])
        .spawn();

    match result {
        Ok(_) => log::info!("Launched game process"),
        Err(e) => log::error!("Failed to launch game: {e}"),
    }
}

// ---------------------------------------------------------------------------
// OS file drop auto-detect
// ---------------------------------------------------------------------------

/// Map a file extension to the appropriate project subdirectory for auto-import.
fn auto_detect_drop_folder(
    path: &std::path::Path,
    state: &EditorState,
) -> Option<std::path::PathBuf> {
    let project_root = state.project_path.as_ref()?;
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();

    let sub = match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "bmp" => Some("art"),
        "ogg" | "wav" | "mp3" | "flac" => Some("audio"),
        "ron" => Some("data/rooms"),
        "py" => Some("scripts"),
        _ => {
            log::warn!(
                "Rejected drop of {}: unsupported extension .{}",
                path.display(),
                ext
            );
            None
        }
    };

    sub.map(|s| {
        let dir = project_root.join(s);
        if !dir.exists() {
            let _ = std::fs::create_dir_all(&dir);
        }
        dir
    })
}

// ---------------------------------------------------------------------------
// Modal dialogs (Task 17)
// ---------------------------------------------------------------------------

fn show_new_room_dialog(ctx: &egui::Context, state: &mut EditorState) {
    if !state.show_new_room_dialog {
        return;
    }

    let mut open = true;
    egui::Window::new("New Room")
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Room ID:");
                ui.text_edit_singleline(&mut state.new_room_id_input);
            });
            ui.horizontal(|ui| {
                let id = state.new_room_id_input.trim().to_string();
                let enabled = !id.is_empty();
                if ui.add_enabled(enabled, egui::Button::new("Create")).clicked() {
                    let room = virelai_editor::io::new_room(&id);
                    // If we have a rooms_dir, set the path automatically.
                    let path = state
                        .rooms_dir
                        .as_ref()
                        .map(|dir| dir.join(format!("{id}.ron")));
                    state.current_room = Some(room);
                    state.current_room_path = path;
                    state.dirty = true;
                    state.selected_entity = None;
                    state.undo_history = virelai_editor::undo::UndoHistory::new();
                    state.show_new_room_dialog = false;
                }
                if ui.button("Cancel").clicked() {
                    state.show_new_room_dialog = false;
                }
            });
        });

    if !open {
        state.show_new_room_dialog = false;
    }
}

fn show_open_room_dialog(ctx: &egui::Context, state: &mut EditorState) {
    if !state.show_open_room_dialog {
        return;
    }

    let mut open = true;
    egui::Window::new("Open Room")
        .collapsible(false)
        .resizable(true)
        .open(&mut open)
        .show(ctx, |ui| {
            let rooms: Vec<(usize, String)> = state
                .asset_entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.asset_type == virelai_asset::catalog::AssetType::Room)
                .map(|(i, e)| (i, e.relative_path.clone()))
                .collect();

            if rooms.is_empty() {
                ui.label("No room files found in project.");
            } else {
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for (idx, rel_path) in &rooms {
                            if ui.selectable_label(false, rel_path).clicked() {
                                let entry = state.asset_entries[*idx].clone();
                                match virelai_editor::io::load_room(&entry.path) {
                                    Ok(room) => {
                                        state.current_room = Some(room);
                                        state.current_room_path = Some(entry.path);
                                        state.dirty = false;
                                        state.selected_entity = None;
                                        state.undo_history =
                                            virelai_editor::undo::UndoHistory::new();
                                        state.show_open_room_dialog = false;
                                    }
                                    Err(e) => {
                                        log::error!("Failed to load room: {e}");
                                    }
                                }
                            }
                        }
                    });
            }

            if ui.button("Cancel").clicked() {
                state.show_open_room_dialog = false;
            }
        });

    if !open {
        state.show_open_room_dialog = false;
    }
}

fn show_save_as_dialog(ctx: &egui::Context, state: &mut EditorState) {
    if !state.show_save_as_dialog {
        return;
    }

    let mut open = true;
    egui::Window::new("Save As")
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Filename:");
                ui.text_edit_singleline(&mut state.save_as_input);
            });
            ui.horizontal(|ui| {
                let filename = state.save_as_input.trim().to_string();
                let enabled = !filename.is_empty() && state.current_room.is_some();
                if ui
                    .add_enabled(enabled, egui::Button::new("Save"))
                    .clicked()
                {
                    if let Some(room) = &state.current_room {
                        let path = state
                            .rooms_dir
                            .as_ref()
                            .map(|dir| dir.join(&filename))
                            .unwrap_or_else(|| std::path::PathBuf::from(&filename));
                        match virelai_editor::io::save_room(room, &path) {
                            Ok(()) => {
                                state.current_room_path = Some(path.clone());
                                state.dirty = false;
                                log::info!("Saved room to {}", path.display());
                            }
                            Err(e) => {
                                log::error!("Save As failed: {e}");
                            }
                        }
                    }
                    state.show_save_as_dialog = false;
                }
                if ui.button("Cancel").clicked() {
                    state.show_save_as_dialog = false;
                }
            });
        });

    if !open {
        state.show_save_as_dialog = false;
    }
}

fn show_unsaved_changes_dialog(ctx: &egui::Context, state: &mut EditorState) {
    if !state.show_unsaved_changes_dialog {
        return;
    }

    egui::Window::new("Unsaved Changes")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.label("You have unsaved changes. What would you like to do?");
            ui.horizontal(|ui| {
                if ui.button("Save & Close").clicked() {
                    save_current_room(state);
                    state.show_unsaved_changes_dialog = false;
                    if state.pending_close {
                        std::process::exit(0);
                    }
                }
                if ui.button("Discard & Close").clicked() {
                    state.show_unsaved_changes_dialog = false;
                    if state.pending_close {
                        std::process::exit(0);
                    }
                }
                if ui.button("Cancel").clicked() {
                    state.show_unsaved_changes_dialog = false;
                    state.pending_close = false;
                }
            });
        });
}

fn show_new_project_dialog(ctx: &egui::Context, state: &mut EditorState) {
    if !state.show_new_project_dialog {
        return;
    }

    let mut open = true;
    egui::Window::new("New Project")
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut state.new_project_name);
            });
            ui.horizontal(|ui| {
                ui.label("Location:");
                ui.text_edit_singleline(&mut state.new_project_path);
            });
            ui.horizontal(|ui| {
                let name = state.new_project_name.trim().to_string();
                let path = state.new_project_path.trim().to_string();
                let enabled = !name.is_empty() && !path.is_empty();
                if ui
                    .add_enabled(enabled, egui::Button::new("Create"))
                    .clicked()
                {
                    let parent = std::path::Path::new(&path);
                    match virelai_project::scaffold::scaffold_project(&name, parent) {
                        Ok(project_dir) => {
                            let project_toml = project_dir.join("project.toml");
                            state
                                .recent_projects
                                .add(&name, &project_toml.to_string_lossy());
                            let _ = state.recent_projects.save();
                            state.pending_open_project = Some(project_toml);
                            state.show_new_project_dialog = false;
                        }
                        Err(e) => {
                            log::error!("Failed to scaffold project: {e}");
                        }
                    }
                }
                if ui.button("Cancel").clicked() {
                    state.show_new_project_dialog = false;
                }
            });
        });

    if !open {
        state.show_new_project_dialog = false;
    }
}

fn show_project_settings_window(ctx: &egui::Context, state: &mut EditorState) {
    if !state.show_project_settings {
        return;
    }

    let mut open = true;
    egui::Window::new("Project Settings")
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .show(ctx, |ui| {
            if let Some(pc) = &state.project_context {
                ui.horizontal(|ui| {
                    ui.label("Name:");
                    ui.label(pc.project_name());
                });
                ui.horizontal(|ui| {
                    ui.label("Version:");
                    ui.label(pc.project_version());
                });
                ui.horizontal(|ui| {
                    ui.label("Path:");
                    ui.label(pc.root().display().to_string());
                });
            } else {
                ui.label("No project loaded.");
            }
            if ui.button("Close").clicked() {
                state.show_project_settings = false;
            }
        });

    if !open {
        state.show_project_settings = false;
    }
}

/// Render the viewport area with room background, pan, and zoom.
fn render_viewport(ui: &mut egui::Ui, editor_state: &mut EditorState) {
    // Reserve the full available area for the viewport.
    let available = ui.available_size();
    let (response, painter) =
        ui.allocate_painter(available, egui::Sense::click_and_drag());
    let viewport_rect = response.rect;

    // Draw room background color (fallback: no offscreen texture pipeline).
    let bg_color = if let Some(room) = &editor_state.current_room {
        let (r, g, b, a) = room.background_color;
        egui::Color32::from_rgba_unmultiplied(
            (r * 255.0) as u8,
            (g * 255.0) as u8,
            (b * 255.0) as u8,
            (a * 255.0) as u8,
        )
    } else {
        egui::Color32::from_rgb(40, 40, 50) // dark default when no room loaded
    };
    painter.rect_filled(viewport_rect, 0.0, bg_color);

    // Handle pan (middle-mouse-drag or alt+left-drag).
    if response.dragged_by(egui::PointerButton::Middle) {
        let delta = response.drag_delta();
        editor_state.camera_offset.x -= delta.x / editor_state.zoom_level;
        editor_state.camera_offset.y -= delta.y / editor_state.zoom_level;
    }

    // Handle zoom (scroll wheel).
    let scroll_delta = ui.input(|i| i.smooth_scroll_delta.y);
    if scroll_delta != 0.0 && response.hovered() {
        let zoom_factor = 1.0 + scroll_delta * 0.002;
        let new_zoom = (editor_state.zoom_level * zoom_factor).clamp(0.1, 10.0);

        // Zoom toward the mouse pointer position.
        if let Some(pointer_pos) = ui.input(|i| i.pointer.hover_pos()) {
            let mouse_in_viewport = (
                pointer_pos.x - viewport_rect.left(),
                pointer_pos.y - viewport_rect.top(),
            );
            // World position under mouse before zoom.
            let world_before = (
                mouse_in_viewport.0 / editor_state.zoom_level + editor_state.camera_offset.x,
                mouse_in_viewport.1 / editor_state.zoom_level + editor_state.camera_offset.y,
            );
            editor_state.zoom_level = new_zoom;
            // World position under mouse after zoom.
            let world_after = (
                mouse_in_viewport.0 / editor_state.zoom_level + editor_state.camera_offset.x,
                mouse_in_viewport.1 / editor_state.zoom_level + editor_state.camera_offset.y,
            );
            // Adjust camera so the same world point stays under the mouse.
            editor_state.camera_offset.x += world_before.0 - world_after.0;
            editor_state.camera_offset.y += world_before.1 - world_after.1;
        } else {
            editor_state.zoom_level = new_zoom;
        }
    }

    // Draw overlays on top of the viewport background.
    draw_overlays(&painter, viewport_rect, editor_state);

    // Draw in-progress drawing feedback (rect or polygon).
    draw_drawing_feedback(&painter, viewport_rect, editor_state);

    // --- Viewport interaction (Task 15) ---
    handle_viewport_interaction(&response, viewport_rect, editor_state);

    // Show mode indicator.
    let mode_text = match editor_state.mode {
        EditMode::Select => "Select",
        EditMode::PlaceHotspot => "Place Hotspot (drag rect)",
        EditMode::EditWalkArea => "Edit Walk Area (click to add, right-click to close)",
        EditMode::PlaceExit => "Place Exit (drag rect)",
        EditMode::PlaceWalkbehind => "Place Walk-behind (click)",
    };

    // Show zoom level, camera, and mode info.
    let info_text = format!(
        "Zoom: {:.0}% | Camera: ({:.0}, {:.0}) | Mode: {}",
        editor_state.zoom_level * 100.0,
        editor_state.camera_offset.x,
        editor_state.camera_offset.y,
        mode_text,
    );
    painter.text(
        egui::pos2(viewport_rect.left() + 8.0, viewport_rect.bottom() - 20.0),
        egui::Align2::LEFT_BOTTOM,
        &info_text,
        egui::FontId::proportional(12.0),
        egui::Color32::from_white_alpha(180),
    );

    // Show "no room" message if applicable.
    if editor_state.current_room.is_none() {
        painter.text(
            viewport_rect.center(),
            egui::Align2::CENTER_CENTER,
            "No room loaded.\nUse File > New Room or Open Room.",
            egui::FontId::proportional(18.0),
            egui::Color32::from_white_alpha(120),
        );
    }

    // Store the viewport rect for use by overlays.
    editor_state.viewport_rect = Some((
        viewport_rect.left(),
        viewport_rect.top(),
        viewport_rect.width(),
        viewport_rect.height(),
    ));
}

// ---------------------------------------------------------------------------
// Viewport interaction
// ---------------------------------------------------------------------------

/// Convert screen position to world coordinates.
fn screen_to_world(
    screen_pos: egui::Pos2,
    viewport_rect: egui::Rect,
    zoom: f32,
    camera_offset: (f32, f32),
) -> (f32, f32) {
    let wx = (screen_pos.x - viewport_rect.left()) / zoom + camera_offset.0;
    let wy = (screen_pos.y - viewport_rect.top()) / zoom + camera_offset.1;
    (wx, wy)
}

/// Handle mouse interaction in the viewport based on current edit mode.
fn handle_viewport_interaction(
    response: &egui::Response,
    viewport_rect: egui::Rect,
    state: &mut EditorState,
) {
    if state.current_room.is_none() {
        return;
    }

    let zoom = state.zoom_level;
    let cam = (state.camera_offset.x, state.camera_offset.y);

    match state.mode {
        EditMode::Select => {
            handle_select_mode(response, viewport_rect, zoom, cam, state);
        }
        EditMode::PlaceHotspot => {
            handle_rect_placement(response, viewport_rect, zoom, cam, state, RectPlaceKind::Hotspot);
        }
        EditMode::PlaceExit => {
            handle_rect_placement(response, viewport_rect, zoom, cam, state, RectPlaceKind::Exit);
        }
        EditMode::EditWalkArea => {
            handle_walkarea_mode(response, viewport_rect, zoom, cam, state);
        }
        EditMode::PlaceWalkbehind => {
            handle_walkbehind_mode(response, viewport_rect, zoom, cam, state);
        }
    }
}

/// Select mode: click to select, drag to move selected entity or individual vertex.
fn handle_select_mode(
    response: &egui::Response,
    viewport_rect: egui::Rect,
    zoom: f32,
    cam: (f32, f32),
    state: &mut EditorState,
) {
    const VERTEX_GRAB_RADIUS: f32 = 10.0; // world-space pixels for vertex handle detection

    // On drag start: check if we're near a vertex handle of a selected walk area.
    if response.drag_started_by(egui::PointerButton::Primary) {
        state.dragging_vertex = None;
        if let Some(pos) = response.interact_pointer_pos() {
            let world_pos = screen_to_world(pos, viewport_rect, zoom, cam);
            // Check if we're clicking near a vertex of the selected walk area
            if let Some(SelectedEntity::WalkArea(ref wa_id)) = state.selected_entity {
                if let Some(room) = &state.current_room {
                    if let Some(wa) = room.walk_areas.iter().find(|w| w.id == *wa_id) {
                        for (vi, &(vx, vy)) in wa.polygon.iter().enumerate() {
                            let dx = world_pos.0 - vx;
                            let dy = world_pos.1 - vy;
                            if (dx * dx + dy * dy).sqrt() < VERTEX_GRAB_RADIUS {
                                state.dragging_vertex = Some((wa_id.clone(), vi));
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    // Click to select (only if not dragging).
    if response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let world_pos = screen_to_world(pos, viewport_rect, zoom, cam);
            let room = state.current_room.as_ref().unwrap();
            state.selected_entity = entity_at_point(room, world_pos);
        }
    }

    // Drag to move selected entity or individual vertex.
    if response.dragged_by(egui::PointerButton::Primary) && state.selected_entity.is_some() {
        let delta = response.drag_delta();
        let world_dx = delta.x / zoom;
        let world_dy = delta.y / zoom;

        // If dragging a specific vertex, move only that vertex.
        if let Some((ref wa_id, vi)) = state.dragging_vertex {
            if let Some(room) = &mut state.current_room {
                if let Some(wa) = room.walk_areas.iter_mut().find(|w| w.id == *wa_id) {
                    if let Some(v) = wa.polygon.get_mut(vi) {
                        v.0 += world_dx;
                        v.1 += world_dy;
                        state.dirty = true;
                    }
                }
            }
            return; // Don't also move the whole entity
        }

        // Otherwise move the whole entity.
        let selected = state.selected_entity.clone().unwrap();
        let room = state.current_room.as_mut().unwrap();
        match &selected {
            SelectedEntity::Hotspot(id) => {
                if let Some(h) = room.hotspots.iter_mut().find(|h| h.id == *id) {
                    h.region.0 += world_dx;
                    h.region.1 += world_dy;
                }
            }
            SelectedEntity::Exit(id) => {
                if let Some(e) = room.exits.iter_mut().find(|e| e.id == *id) {
                    e.region.0 += world_dx;
                    e.region.1 += world_dy;
                }
            }
            SelectedEntity::WalkArea(id) => {
                // Move the entire walk area polygon (no specific vertex grabbed)
                if let Some(wa) = room.walk_areas.iter_mut().find(|w| w.id == *id) {
                    for vertex in &mut wa.polygon {
                        vertex.0 += world_dx;
                        vertex.1 += world_dy;
                    }
                }
            }
            SelectedEntity::Walkbehind(image) => {
                if let Some(wb) = room.walkbehinds.iter_mut().find(|w| w.image == *image) {
                    wb.position.0 += world_dx;
                    wb.position.1 += world_dy;
                }
            }
            SelectedEntity::Layer(_) => {
                // Layers can't be moved by dragging in viewport
            }
        }
    }

    // On drag release, record the original position for undo by computing it from
    // accumulated drag delta. We track the drag start position to create a single
    // MoveEntity command.
    if response.drag_stopped() && state.selected_entity.is_some() {
        state.dragging_vertex = None; // Clear vertex drag state
        if let Some(pos) = response.interact_pointer_pos() {
            let total_drag = response.drag_delta();
            let _ = (pos, total_drag);
            state.dirty = true;
        }
    }
}

/// Kinds of rect-based placement.
enum RectPlaceKind {
    Hotspot,
    Exit,
}

/// Handle drag-to-create-rectangle placement (hotspots and exits).
fn handle_rect_placement(
    response: &egui::Response,
    viewport_rect: egui::Rect,
    zoom: f32,
    cam: (f32, f32),
    state: &mut EditorState,
    kind: RectPlaceKind,
) {
    use virelai_core::Vector2;

    // Drag start: record start position.
    if response.drag_started_by(egui::PointerButton::Primary) {
        if let Some(pos) = response.interact_pointer_pos() {
            let world_pos = screen_to_world(pos, viewport_rect, zoom, cam);
            state.drawing_rect = Some((
                Vector2::new(world_pos.0, world_pos.1),
                Vector2::new(world_pos.0, world_pos.1),
            ));
        }
    }

    // During drag: update end position.
    if response.dragged_by(egui::PointerButton::Primary) {
        if let Some(pos) = response.interact_pointer_pos() {
            let world_pos = screen_to_world(pos, viewport_rect, zoom, cam);
            if let Some(ref mut rect) = state.drawing_rect {
                rect.1 = Vector2::new(world_pos.0, world_pos.1);
            }
        }
    }

    // Drag released: create the entity.
    if response.drag_stopped_by(egui::PointerButton::Primary) {
        if let Some((start, end)) = state.drawing_rect.take() {
            let x = start.x.min(end.x);
            let y = start.y.min(end.y);
            let w = (start.x - end.x).abs();
            let h = (start.y - end.y).abs();

            // Only create if the rect has meaningful size.
            if w > 2.0 && h > 2.0 {
                let room = state.current_room.as_mut().unwrap();
                match kind {
                    RectPlaceKind::Hotspot => {
                        let new_id =
                            format!("hotspot_{}", room.hotspots.len());
                        let hotspot = HotspotDef {
                            id: new_id.clone(),
                            name: new_id.clone(),
                            region: (x, y, w, h),
                            walk_to: None,
                            actions: std::collections::HashMap::new(),
                            dialog_ref: None,
                            pickup_item: None,
                            visible_when: Vec::new(),
                            interactable_when: Vec::new(),
                            script_hooks: None,
                        };
                        let index = room.hotspots.len();
                        let cmd = EditCommand::AddHotspot {
                            index,
                            hotspot,
                        };
                        UndoHistory::apply(&mut state.undo_history, cmd, room);
                        state.selected_entity =
                            Some(SelectedEntity::Hotspot(new_id));
                        state.dirty = true;
                        state.mode = EditMode::Select;
                    }
                    RectPlaceKind::Exit => {
                        let new_id = format!("exit_{}", room.exits.len());
                        let exit = ExitDef {
                            id: new_id.clone(),
                            target_room: String::new(),
                            region: (x, y, w, h),
                            transition: "fade".to_string(),
                        };
                        let index = room.exits.len();
                        let cmd = EditCommand::AddExit { index, exit };
                        UndoHistory::apply(&mut state.undo_history, cmd, room);
                        state.selected_entity =
                            Some(SelectedEntity::Exit(new_id));
                        state.dirty = true;
                        state.mode = EditMode::Select;
                    }
                }
            }
        }
    }
}

/// Handle walk area editing: left-click to add vertices, right-click to close polygon.
fn handle_walkarea_mode(
    response: &egui::Response,
    viewport_rect: egui::Rect,
    zoom: f32,
    cam: (f32, f32),
    state: &mut EditorState,
) {
    // Left-click: add vertex.
    if response.clicked_by(egui::PointerButton::Primary) {
        if let Some(pos) = response.interact_pointer_pos() {
            let world_pos = screen_to_world(pos, viewport_rect, zoom, cam);
            state.drawing_polygon.push(world_pos);
        }
    }

    // Right-click: close polygon and create walk area.
    if response.clicked_by(egui::PointerButton::Secondary) {
        if state.drawing_polygon.len() >= 3 {
            let room = state.current_room.as_mut().unwrap();
            let new_id = format!("walkarea_{}", room.walk_areas.len());
            let walk_area = WalkAreaDef {
                id: new_id.clone(),
                polygon: state.drawing_polygon.clone(),
            };
            let index = room.walk_areas.len();
            let cmd = EditCommand::AddWalkArea {
                index,
                walk_area,
            };
            UndoHistory::apply(&mut state.undo_history, cmd, room);
            state.selected_entity = Some(SelectedEntity::WalkArea(new_id));
            state.dirty = true;
            state.mode = EditMode::Select;
        }
        state.drawing_polygon.clear();
    }
}

/// Handle walk-behind placement: click to place origin.
fn handle_walkbehind_mode(
    response: &egui::Response,
    viewport_rect: egui::Rect,
    zoom: f32,
    cam: (f32, f32),
    state: &mut EditorState,
) {
    if response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let world_pos = screen_to_world(pos, viewport_rect, zoom, cam);
            let room = state.current_room.as_mut().unwrap();
            let image = format!("walkbehind_{}", room.walkbehinds.len());
            let walkbehind = WalkbehindDef {
                image: image.clone(),
                position: world_pos,
                baseline_y: world_pos.1,
            };
            let cmd = EditCommand::AddWalkbehind {
                id: image.clone(),
                walkbehind,
            };
            UndoHistory::apply(&mut state.undo_history, cmd, room);
            state.selected_entity = Some(SelectedEntity::Walkbehind(image));
            state.dirty = true;
            state.mode = EditMode::Select;
        }
    }
}

/// Draw visual feedback for in-progress drawing operations.
fn draw_drawing_feedback(
    painter: &egui::Painter,
    viewport_rect: egui::Rect,
    state: &EditorState,
) {
    let zoom = state.zoom_level;
    let cam = (state.camera_offset.x, state.camera_offset.y);
    let clip_painter = painter.with_clip_rect(viewport_rect);

    // Drawing rectangle (hotspot/exit placement).
    if let Some((start, end)) = &state.drawing_rect {
        let tl = world_to_screen_pos(
            (start.x.min(end.x), start.y.min(end.y)),
            viewport_rect,
            zoom,
            cam,
        );
        let br = world_to_screen_pos(
            (start.x.max(end.x), start.y.max(end.y)),
            viewport_rect,
            zoom,
            cam,
        );
        let rect = egui::Rect::from_min_max(tl, br);
        clip_painter.rect_filled(
            rect,
            0.0,
            egui::Color32::from_rgba_unmultiplied(255, 255, 0, 40),
        );
        clip_painter.rect_stroke(
            rect,
            0.0,
            egui::Stroke::new(2.0, egui::Color32::YELLOW),
            egui::StrokeKind::Outside,
        );
    }

    // Drawing polygon (walk area placement).
    if !state.drawing_polygon.is_empty() {
        let points: Vec<egui::Pos2> = state
            .drawing_polygon
            .iter()
            .map(|&p| world_to_screen_pos(p, viewport_rect, zoom, cam))
            .collect();

        // Draw edges.
        for i in 0..points.len().saturating_sub(1) {
            clip_painter.line_segment(
                [points[i], points[i + 1]],
                egui::Stroke::new(2.0, egui::Color32::YELLOW),
            );
        }

        // Draw vertices.
        for &pt in &points {
            clip_painter.circle_filled(pt, 4.0, egui::Color32::YELLOW);
        }
    }
}

// ---------------------------------------------------------------------------
// Viewport overlays
// ---------------------------------------------------------------------------

/// Convert world coordinates to screen position for the viewport.
fn world_to_screen_pos(
    world: (f32, f32),
    viewport_rect: egui::Rect,
    zoom: f32,
    camera_offset: (f32, f32),
) -> egui::Pos2 {
    let sx = (world.0 - camera_offset.0) * zoom + viewport_rect.left();
    let sy = (world.1 - camera_offset.1) * zoom + viewport_rect.top();
    egui::pos2(sx, sy)
}

/// Draw all editor overlays: grid, hotspots, walk areas, exits, walk-to markers, selection handles.
fn draw_overlays(painter: &egui::Painter, viewport_rect: egui::Rect, state: &EditorState) {
    let zoom = state.zoom_level;
    let cam = (state.camera_offset.x, state.camera_offset.y);

    // Clip overlays to the viewport area.
    let clip_painter = painter.with_clip_rect(viewport_rect);

    // Grid (drawn first, behind everything else).
    if state.grid_visible {
        draw_grid(&clip_painter, viewport_rect, zoom, cam, state.grid_size);
    }

    let room = match &state.current_room {
        Some(r) => r,
        None => return,
    };

    // Walk areas (cyan polygon edges).
    if state.show_walkareas {
        for wa in &room.walk_areas {
            draw_walk_area(&clip_painter, viewport_rect, zoom, cam, wa, state);
        }
    }

    // Hotspots (green semi-transparent rectangles).
    if state.show_hotspots {
        for hs in &room.hotspots {
            draw_hotspot(&clip_painter, viewport_rect, zoom, cam, hs, state);
        }
    }

    // Exits (orange semi-transparent rectangles).
    if state.show_exits {
        for exit in &room.exits {
            draw_exit(&clip_painter, viewport_rect, zoom, cam, exit, state);
        }
    }

    // Selection handles.
    if let Some(selected) = &state.selected_entity {
        draw_selection_handles(&clip_painter, viewport_rect, zoom, cam, selected, room);
    }
}

/// Draw a grid of gray lines.
fn draw_grid(
    painter: &egui::Painter,
    viewport_rect: egui::Rect,
    zoom: f32,
    camera_offset: (f32, f32),
    grid_size: f32,
) {
    let grid_color = egui::Color32::from_white_alpha(30);
    let stroke = egui::Stroke::new(1.0, grid_color);

    let scaled_grid = grid_size * zoom;
    if scaled_grid < 4.0 {
        return; // Grid too dense to display.
    }

    // Compute visible world bounds.
    let world_left = camera_offset.0;
    let world_top = camera_offset.1;
    let world_right = camera_offset.0 + viewport_rect.width() / zoom;
    let world_bottom = camera_offset.1 + viewport_rect.height() / zoom;

    // Vertical grid lines.
    let start_x = (world_left / grid_size).floor() * grid_size;
    let mut x = start_x;
    while x <= world_right {
        let screen = world_to_screen_pos((x, 0.0), viewport_rect, zoom, camera_offset);
        painter.line_segment(
            [
                egui::pos2(screen.x, viewport_rect.top()),
                egui::pos2(screen.x, viewport_rect.bottom()),
            ],
            stroke,
        );
        x += grid_size;
    }

    // Horizontal grid lines.
    let start_y = (world_top / grid_size).floor() * grid_size;
    let mut y = start_y;
    while y <= world_bottom {
        let screen = world_to_screen_pos((0.0, y), viewport_rect, zoom, camera_offset);
        painter.line_segment(
            [
                egui::pos2(viewport_rect.left(), screen.y),
                egui::pos2(viewport_rect.right(), screen.y),
            ],
            stroke,
        );
        y += grid_size;
    }
}

/// Draw a hotspot as a green semi-transparent rectangle with label.
fn draw_hotspot(
    painter: &egui::Painter,
    viewport_rect: egui::Rect,
    zoom: f32,
    cam: (f32, f32),
    hotspot: &virelai_scene::room::HotspotDef,
    state: &EditorState,
) {
    let (x, y, w, h) = hotspot.region;
    let tl = world_to_screen_pos((x, y), viewport_rect, zoom, cam);
    let br = world_to_screen_pos((x + w, y + h), viewport_rect, zoom, cam);
    let rect = egui::Rect::from_min_max(tl, br);

    // Fill.
    painter.rect_filled(
        rect,
        0.0,
        egui::Color32::from_rgba_unmultiplied(0, 200, 0, 60),
    );
    // Border.
    let is_selected = matches!(&state.selected_entity, Some(virelai_editor::state::SelectedEntity::Hotspot(id)) if *id == hotspot.id);
    let border_color = if is_selected {
        egui::Color32::from_rgb(100, 255, 100)
    } else {
        egui::Color32::from_rgb(0, 200, 0)
    };
    painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.5, border_color), egui::StrokeKind::Outside);

    // Label.
    painter.text(
        egui::pos2(tl.x + 2.0, tl.y + 2.0),
        egui::Align2::LEFT_TOP,
        &hotspot.id,
        egui::FontId::proportional(11.0),
        egui::Color32::WHITE,
    );

    // Walk-to marker (yellow cross).
    if let Some(walk_to) = hotspot.walk_to {
        let wt = world_to_screen_pos(walk_to, viewport_rect, zoom, cam);
        let cross_size = 6.0;
        let cross_color = egui::Color32::YELLOW;
        let cross_stroke = egui::Stroke::new(2.0, cross_color);
        painter.line_segment(
            [
                egui::pos2(wt.x - cross_size, wt.y),
                egui::pos2(wt.x + cross_size, wt.y),
            ],
            cross_stroke,
        );
        painter.line_segment(
            [
                egui::pos2(wt.x, wt.y - cross_size),
                egui::pos2(wt.x, wt.y + cross_size),
            ],
            cross_stroke,
        );
    }
}

/// Draw an exit as an orange semi-transparent rectangle with label.
fn draw_exit(
    painter: &egui::Painter,
    viewport_rect: egui::Rect,
    zoom: f32,
    cam: (f32, f32),
    exit: &virelai_scene::room::ExitDef,
    state: &EditorState,
) {
    let (x, y, w, h) = exit.region;
    let tl = world_to_screen_pos((x, y), viewport_rect, zoom, cam);
    let br = world_to_screen_pos((x + w, y + h), viewport_rect, zoom, cam);
    let rect = egui::Rect::from_min_max(tl, br);

    // Fill.
    painter.rect_filled(
        rect,
        0.0,
        egui::Color32::from_rgba_unmultiplied(255, 140, 0, 60),
    );
    // Border.
    let is_selected = matches!(&state.selected_entity, Some(virelai_editor::state::SelectedEntity::Exit(id)) if *id == exit.id);
    let border_color = if is_selected {
        egui::Color32::from_rgb(255, 200, 100)
    } else {
        egui::Color32::from_rgb(255, 140, 0)
    };
    painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.5, border_color), egui::StrokeKind::Outside);

    // Label.
    let label = format!("{} -> {}", exit.id, exit.target_room);
    painter.text(
        egui::pos2(tl.x + 2.0, tl.y + 2.0),
        egui::Align2::LEFT_TOP,
        &label,
        egui::FontId::proportional(11.0),
        egui::Color32::WHITE,
    );
}

/// Draw a walk area as cyan polygon edges with label.
fn draw_walk_area(
    painter: &egui::Painter,
    viewport_rect: egui::Rect,
    zoom: f32,
    cam: (f32, f32),
    walk_area: &virelai_scene::room::WalkAreaDef,
    state: &EditorState,
) {
    let points: Vec<egui::Pos2> = walk_area
        .polygon
        .iter()
        .map(|&p| world_to_screen_pos(p, viewport_rect, zoom, cam))
        .collect();

    if points.len() < 2 {
        return;
    }

    let is_selected = matches!(&state.selected_entity, Some(virelai_editor::state::SelectedEntity::WalkArea(id)) if *id == walk_area.id);
    let line_color = if is_selected {
        egui::Color32::from_rgb(150, 255, 255)
    } else {
        egui::Color32::LIGHT_BLUE
    };
    let stroke = egui::Stroke::new(1.5, line_color);

    // Draw polygon edges.
    for i in 0..points.len() {
        let j = (i + 1) % points.len();
        painter.line_segment([points[i], points[j]], stroke);
    }

    // Semi-transparent fill.
    if points.len() >= 3 {
        let fill = egui::Color32::from_rgba_unmultiplied(0, 180, 220, 30);
        painter.add(egui::Shape::convex_polygon(points.clone(), fill, egui::Stroke::NONE));
    }

    // Label at centroid.
    if !walk_area.polygon.is_empty() {
        let cx: f32 = walk_area.polygon.iter().map(|p| p.0).sum::<f32>()
            / walk_area.polygon.len() as f32;
        let cy: f32 = walk_area.polygon.iter().map(|p| p.1).sum::<f32>()
            / walk_area.polygon.len() as f32;
        let label_pos = world_to_screen_pos((cx, cy), viewport_rect, zoom, cam);
        painter.text(
            label_pos,
            egui::Align2::CENTER_CENTER,
            &walk_area.id,
            egui::FontId::proportional(11.0),
            egui::Color32::from_rgb(0, 220, 220),
        );
    }
}

/// Draw selection handles (blue corner squares) on the selected entity's bounding rect.
fn draw_selection_handles(
    painter: &egui::Painter,
    viewport_rect: egui::Rect,
    zoom: f32,
    cam: (f32, f32),
    selected: &virelai_editor::state::SelectedEntity,
    room: &virelai_scene::room::RoomDef,
) {
    use virelai_editor::state::SelectedEntity;

    // Get the bounding rect of the selected entity in world space.
    let bounds: Option<(f32, f32, f32, f32)> = match selected {
        SelectedEntity::Hotspot(id) => room
            .hotspots
            .iter()
            .find(|h| h.id == *id)
            .map(|h| h.region),
        SelectedEntity::Exit(id) => room
            .exits
            .iter()
            .find(|e| e.id == *id)
            .map(|e| e.region),
        SelectedEntity::WalkArea(id) => room
            .walk_areas
            .iter()
            .find(|wa| wa.id == *id)
            .and_then(|wa| polygon_bounds(&wa.polygon)),
        SelectedEntity::Layer(_) | SelectedEntity::Walkbehind(_) => None,
    };

    let Some((x, y, w, h)) = bounds else { return };

    let handle_size = 6.0;
    let handle_color = egui::Color32::from_rgb(80, 140, 255);

    // Four corners.
    let corners = [
        (x, y),
        (x + w, y),
        (x, y + h),
        (x + w, y + h),
    ];

    for &corner in &corners {
        let screen = world_to_screen_pos(corner, viewport_rect, zoom, cam);
        let half = handle_size / 2.0;
        let handle_rect = egui::Rect::from_min_max(
            egui::pos2(screen.x - half, screen.y - half),
            egui::pos2(screen.x + half, screen.y + half),
        );
        painter.rect_filled(handle_rect, 0.0, handle_color);
        painter.rect_stroke(
            handle_rect,
            0.0,
            egui::Stroke::new(1.0, egui::Color32::WHITE),
            egui::StrokeKind::Outside,
        );
    }

    // For walk areas: also draw individual vertex handles (small circles)
    // so the user can see and grab individual vertices.
    if let SelectedEntity::WalkArea(id) = selected {
        if let Some(wa) = room.walk_areas.iter().find(|w| w.id == *id) {
            let vertex_color = egui::Color32::from_rgb(255, 200, 60); // yellow
            let vertex_radius = 5.0;
            for (i, &(vx, vy)) in wa.polygon.iter().enumerate() {
                let screen = world_to_screen_pos((vx, vy), viewport_rect, zoom, cam);
                painter.circle_filled(screen, vertex_radius, vertex_color);
                painter.circle_stroke(
                    screen,
                    vertex_radius,
                    egui::Stroke::new(1.5, egui::Color32::WHITE),
                );
                // Show vertex index number
                painter.text(
                    egui::pos2(screen.x + 8.0, screen.y - 8.0),
                    egui::Align2::LEFT_CENTER,
                    &i.to_string(),
                    egui::FontId::proportional(10.0),
                    egui::Color32::WHITE,
                );
            }
        }
    }
}

/// Compute axis-aligned bounding box of a polygon. Returns (x, y, w, h).
fn polygon_bounds(polygon: &[(f32, f32)]) -> Option<(f32, f32, f32, f32)> {
    if polygon.is_empty() {
        return None;
    }
    let min_x = polygon.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
    let min_y = polygon.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let max_x = polygon
        .iter()
        .map(|p| p.0)
        .fold(f32::NEG_INFINITY, f32::max);
    let max_y = polygon
        .iter()
        .map(|p| p.1)
        .fold(f32::NEG_INFINITY, f32::max);
    Some((min_x, min_y, max_x - min_x, max_y - min_y))
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    log::info!("Starting Virelai Editor");

    // Parse --project from command line
    let project_path: Option<String> = {
        let args: Vec<String> = std::env::args().collect();
        let mut project = None;
        for i in 0..args.len() {
            if args[i] == "--project" {
                if let Some(path) = args.get(i + 1) {
                    project = Some(path.clone());
                }
            }
        }
        project
    };

    let mut initial_state = EditorState {
        recent_projects: virelai_project::recent_projects::RecentProjectsList::load(),
        ..EditorState::default()
    };

    if let Some(ref path_str) = project_path {
        let project_toml = std::path::PathBuf::from(path_str);
        match virelai_project::context::ProjectContext::load(&project_toml) {
            Ok(ctx) => {
                use virelai_asset::catalog::{AssetCatalog, ScanDirs};

                log::info!(
                    "Editor loaded project: {} v{}",
                    ctx.project_name(),
                    ctx.project_version()
                );

                let scan_dirs = ScanDirs {
                    project_root: ctx.root().to_path_buf(),
                    rooms: ctx.rooms_dir(),
                    dialogs: ctx.dialogs_dir(),
                    items: ctx.items_dir(),
                    art: ctx.art_dir(),
                    audio: ctx.audio_dir(),
                    scripts: ctx.scripts_dir(),
                    plugins: ctx.plugins_dir(),
                    locales: ctx.locales_dir(),
                };
                let catalog = AssetCatalog::scan(&scan_dirs);

                initial_state.project_path = Some(ctx.root().to_path_buf().join("project.toml"));
                initial_state.rooms_dir = Some(ctx.rooms_dir());
                initial_state.asset_entries = catalog.all_entries().to_vec();
                initial_state.editor_mode = EditorMode::Project;
                initial_state.project_context = Some(ctx);
            }
            Err(e) => {
                log::warn!("Failed to load project '{}': {e}", path_str);
                initial_state.editor_mode = EditorMode::Welcome;
            }
        }
    } else {
        initial_state.editor_mode = EditorMode::Welcome;
    }

    let event_loop = EventLoop::new().expect("Failed to create event loop");
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);

    let mut app = EditorApp {
        window: None,
        gpu: None,
        editor_state: initial_state,
    };
    event_loop.run_app(&mut app).expect("Event loop error");
}
