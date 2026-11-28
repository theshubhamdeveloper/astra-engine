pub mod application;
pub mod camera;
pub mod canvas;
pub mod color;
pub mod input;
pub mod paint;
pub mod renderer;
pub mod resource_manager;
pub mod shapes;
pub mod text;
pub mod texture;
pub mod texture_atlas;
pub mod time;
pub mod transform;

mod batch;
mod buffer;
mod draw_command;
mod render_pipeline;
mod vertex;

pub use application::Application;
pub use canvas::Canvas;
pub use color::Color;
pub use input::{Input, InputEvent, InputState};
pub use paint::Paint;
pub use renderer::Renderer;
pub use resource_manager::{Handle, ResourceManager};
pub use shapes::Rect;
pub use texture::GpuTexture;
pub use texture_atlas::{AtlasRegion, TextureAtlas};
pub use time::Time;
pub use transform::Transform;

use anyhow::Context;
use winit::event_loop::{ControlFlow, EventLoop};

pub use glam;
pub use winit::window;
pub use winit::dpi;
pub use winit::keyboard;

pub fn run_application(mut application: Application) -> anyhow::Result<()> {
    let event_loop = EventLoop::new().context("creating winit event loop")?;
    let control_flow = if application.continuous_rendering() {
        ControlFlow::Poll
    } else {
        ControlFlow::Wait
    };
    event_loop.set_control_flow(control_flow);
    event_loop
        .run_app(&mut application)
        .context("running winit event loop")?;

    match application.take_fatal_error() {
        Some(error) => Err(error),
        None => Ok(()),
    }
}
