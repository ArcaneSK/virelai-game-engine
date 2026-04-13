//! Virelai Scene Editor — application shell.
//!
//! Sets up a winit window with wgpu rendering and egui UI.

use std::sync::Arc;

use egui_wgpu::ScreenDescriptor;
use virelai_editor::state::EditorState;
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
    fn new() -> Self {
        Self {
            window: None,
            gpu: None,
            editor_state: EditorState::default(),
        }
    }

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

        let attrs = WindowAttributes::default()
            .with_title("Virelai Scene Editor")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0));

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
                event_loop.exit();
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
            _ => {}
        }
    }
}

/// Build the editor UI using egui.
#[allow(deprecated)]
fn run_editor_ui(ctx: &egui::Context, editor_state: &mut EditorState) {
    egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("New Room").clicked() {
                    ui.close_menu();
                }
                if ui.button("Open Room...").clicked() {
                    ui.close_menu();
                }
                if ui.button("Save").clicked() {
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Quit").clicked() {
                    std::process::exit(0);
                }
            });
            ui.menu_button("Edit", |ui| {
                if ui.button("Undo").clicked() {
                    ui.close_menu();
                }
                if ui.button("Redo").clicked() {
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
        });
    });

    egui::CentralPanel::default().show(ctx, |ui| {
        render_viewport(ui, editor_state);
    });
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

    // Show zoom level and camera info.
    let info_text = format!(
        "Zoom: {:.0}% | Camera: ({:.0}, {:.0})",
        editor_state.zoom_level * 100.0,
        editor_state.camera_offset.x,
        editor_state.camera_offset.y,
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

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    log::info!("Starting Virelai Scene Editor");

    let event_loop = EventLoop::new().expect("Failed to create event loop");
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);

    let mut app = EditorApp::new();
    event_loop.run_app(&mut app).expect("Event loop error");
}
