// crates/virelai_render/src/window.rs
use virelai_core::{VirelaiError, VirelaiResult};
use winit::dpi::PhysicalSize;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::Window;

/// Configuration for creating the engine window.
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "Virelai Engine".to_string(),
            width: 1280,
            height: 720,
            resizable: true,
        }
    }
}

/// Creates the winit event loop. Call this once at startup.
pub fn create_event_loop() -> VirelaiResult<EventLoop<()>> {
    EventLoop::new().map_err(|e| VirelaiError::Render(format!("Failed to create event loop: {e}")))
}

/// Creates a window on the given event loop.
pub fn create_window(event_loop: &ActiveEventLoop, config: &WindowConfig) -> VirelaiResult<Window> {
    let attrs = Window::default_attributes()
        .with_title(&config.title)
        .with_inner_size(PhysicalSize::new(config.width, config.height))
        .with_resizable(config.resizable);

    event_loop
        .create_window(attrs)
        .map_err(|e| VirelaiError::Render(format!("Failed to create window: {e}")))
}
