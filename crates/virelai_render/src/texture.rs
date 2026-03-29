// crates/virelai_render/src/texture.rs
use virelai_core::{VirelaiError, VirelaiResult};
use wgpu::{Device, Queue, Sampler, Texture, TextureView};
use std::path::Path;

/// Handle to a loaded GPU texture.
pub struct GpuTexture {
    pub texture: Texture,
    pub view: TextureView,
    pub sampler: Sampler,
    pub width: u32,
    pub height: u32,
}

impl GpuTexture {
    /// Load a PNG file from disk into a GPU texture.
    pub fn from_file(device: &Device, queue: &Queue, path: &Path) -> VirelaiResult<Self> {
        let img_data = std::fs::read(path).map_err(|e| {
            VirelaiError::Asset(format!("Failed to read image {}: {e}", path.display()))
        })?;
        Self::from_bytes(device, queue, &img_data)
    }

    /// Create a GPU texture from PNG/image bytes in memory.
    pub fn from_bytes(device: &Device, queue: &Queue, bytes: &[u8]) -> VirelaiResult<Self> {
        let img = image::load_from_memory(bytes)
            .map_err(|e| VirelaiError::Asset(format!("Failed to decode image: {e}")))?;
        let rgba = img.to_rgba8();
        Self::from_rgba(device, queue, &rgba, rgba.width(), rgba.height())
    }

    /// Create a GPU texture from raw RGBA pixel data.
    pub fn from_rgba(
        device: &Device,
        queue: &Queue,
        rgba: &[u8],
        width: u32,
        height: u32,
    ) -> VirelaiResult<Self> {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("virelai_texture"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: Some(height),
            },
            size,
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        Ok(Self { texture, view, sampler, width, height })
    }
}
