// crates/virelai_render/src/renderer.rs
use virelai_core::{Color, VirelaiError, VirelaiResult};
use wgpu::{
    BindGroup, Buffer, Device, DeviceDescriptor, Instance, InstanceDescriptor, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, Surface, SurfaceConfiguration,
    TextureUsages, TextureViewDescriptor,
};
use wgpu::util::DeviceExt;
use winit::window::Window;
use std::sync::Arc;

use crate::camera::Camera2D;
use crate::pipeline::{SpritePipeline, Vertex, QUAD_INDICES};
use crate::sprite::DrawCommand;
use crate::texture::GpuTexture;

/// The core wgpu renderer. Manages GPU device, surface, pipeline, textures, and draw queue.
pub struct Renderer {
    device: Device,
    queue: Queue,
    surface: Surface<'static>,
    surface_config: SurfaceConfiguration,
    clear_color: Color,
    pipeline: SpritePipeline,
    camera_buffer: Buffer,
    camera_bind_group: BindGroup,
    textures: Vec<GpuTexture>,
    texture_bind_groups: Vec<BindGroup>,
    draw_queue: Vec<DrawCommand>,
}

impl Renderer {
    /// Initialize wgpu and create a renderer for the given window.
    pub async fn new(window: Arc<Window>, clear_color: Color) -> VirelaiResult<Self> {
        let size = window.inner_size();

        let instance = Instance::new(InstanceDescriptor::default());

        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| VirelaiError::Render(format!("Failed to create surface: {e}")))?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or_else(|| VirelaiError::Render("No suitable GPU adapter found".into()))?;

        log::info!("Using GPU adapter: {:?}", adapter.get_info().name);

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor::default(), None)
            .await
            .map_err(|e| VirelaiError::Render(format!("Failed to create device: {e}")))?;

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let surface_config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &surface_config);

        // Build the sprite pipeline.
        let pipeline = SpritePipeline::new(&device, surface_format);

        // Create camera uniform buffer with identity data initially.
        let identity: [f32; 16] = [
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ];
        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("camera_uniform_buffer"),
            contents: bytemuck::cast_slice(&identity),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("camera_bind_group"),
            layout: &pipeline.camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        Ok(Self {
            device,
            queue,
            surface,
            surface_config,
            clear_color,
            pipeline,
            camera_buffer,
            camera_bind_group,
            textures: Vec::new(),
            texture_bind_groups: Vec::new(),
            draw_queue: Vec::new(),
        })
    }

    /// Returns a reference to the wgpu device.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Returns a reference to the wgpu queue.
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// Returns the surface texture format.
    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.surface_config.format
    }

    /// Handle window resize.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.surface_config.width = width;
            self.surface_config.height = height;
            self.surface.configure(&self.device, &self.surface_config);
            log::debug!("Resized to {width}x{height}");
        }
    }

    /// Set the clear color.
    pub fn set_clear_color(&mut self, color: Color) {
        self.clear_color = color;
    }

    /// Load a texture from a file on disk. Returns the texture index.
    pub fn load_texture_file(&mut self, path: &std::path::Path) -> VirelaiResult<usize> {
        let tex = GpuTexture::from_file(&self.device, &self.queue, path)?;
        self.register_texture(tex)
    }

    /// Create a texture from raw RGBA pixel data. Returns the texture index.
    pub fn create_texture_rgba(&mut self, rgba: &[u8], width: u32, height: u32) -> VirelaiResult<usize> {
        let tex = GpuTexture::from_rgba(&self.device, &self.queue, rgba, width, height)?;
        self.register_texture(tex)
    }

    /// Register a GpuTexture, create its bind group, and return its index.
    fn register_texture(&mut self, tex: GpuTexture) -> VirelaiResult<usize> {
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("texture_bind_group"),
            layout: &self.pipeline.texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&tex.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&tex.sampler),
                },
            ],
        });
        let index = self.textures.len();
        self.textures.push(tex);
        self.texture_bind_groups.push(bind_group);
        Ok(index)
    }

    /// Remove all loaded textures and their bind groups. Used during room transitions.
    pub fn clear_textures(&mut self) {
        self.textures.clear();
        self.texture_bind_groups.clear();
    }

    /// Returns the number of draw commands currently queued. Call before render() clears the queue.
    pub fn draw_call_count(&self) -> usize {
        self.draw_queue.len()
    }

    /// Returns the number of loaded textures.
    pub fn texture_count(&self) -> usize {
        self.textures.len()
    }

    /// Queue a draw command for the next render call.
    pub fn draw(&mut self, cmd: DrawCommand) {
        self.draw_queue.push(cmd);
    }

    /// Get the dimensions of a loaded texture.
    pub fn texture_size(&self, index: usize) -> Option<(u32, u32)> {
        self.textures.get(index).map(|t| (t.width, t.height))
    }

    /// Render a frame: update camera, sort draw queue, build buffers, render, present.
    pub fn render(&mut self, camera: &Camera2D) -> VirelaiResult<()> {
        // 1. Update camera uniform buffer.
        let camera_data = camera.view_projection();
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::cast_slice(&camera_data));

        // 2. Get surface texture.
        let output = self
            .surface
            .get_current_texture()
            .map_err(|e| VirelaiError::Render(format!("Failed to get surface texture: {e}")))?;

        let view = output.texture.create_view(&TextureViewDescriptor::default());

        // 3. Sort draw queue by depth ascending (painter's algorithm).
        self.draw_queue.sort_by(|a, b| a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal));

        // 4. Build vertex and index buffers from all draw commands.
        let camera_pos = camera.position();
        let camera_x = camera_pos.x;
        let camera_y = camera_pos.y;

        let mut all_vertices: Vec<Vertex> = Vec::new();
        let mut all_indices: Vec<u16> = Vec::new();

        // Track per-command vertex base offset for index generation.
        for cmd in &self.draw_queue {
            let (tex_w, tex_h) = self.textures
                .get(cmd.texture_index)
                .map(|t| (t.width, t.height))
                .unwrap_or((1, 1));
            let verts = cmd.vertices(tex_w, tex_h, camera_x, camera_y);
            let base = all_vertices.len() as u16;
            all_vertices.extend_from_slice(&verts);
            for &idx in &QUAD_INDICES {
                all_indices.push(base + idx);
            }
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("virelai_frame_encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("virelai_sprite_pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: self.clear_color.r as f64,
                            g: self.clear_color.g as f64,
                            b: self.clear_color.b as f64,
                            a: self.clear_color.a as f64,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });

            // 6. If we have vertices, set up pipeline and draw each command.
            if !all_vertices.is_empty() {
                let vertex_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("sprite_vertex_buffer"),
                    contents: bytemuck::cast_slice(&all_vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });
                let index_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("sprite_index_buffer"),
                    contents: bytemuck::cast_slice(&all_indices),
                    usage: wgpu::BufferUsages::INDEX,
                });

                render_pass.set_pipeline(&self.pipeline.render_pipeline);
                render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
                render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);

                for (i, cmd) in self.draw_queue.iter().enumerate() {
                    if let Some(tex_bind_group) = self.texture_bind_groups.get(cmd.texture_index) {
                        render_pass.set_bind_group(1, tex_bind_group, &[]);
                        let base_index = (i * QUAD_INDICES.len()) as u32;
                        let index_count = QUAD_INDICES.len() as u32;
                        render_pass.draw_indexed(base_index..base_index + index_count, 0, 0..1);
                    }
                }
            }
        }

        // 7. Submit and present.
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        // 8. Clear draw queue.
        self.draw_queue.clear();

        Ok(())
    }
}
