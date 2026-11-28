use crate::draw_command::DrawCommand;
use crate::renderer::Renderer;
use crate::text::textbuffer::TextLayout;
use crate::{paint::Paint, shapes::Rect, transform::Transform};
use glam::Vec2;
use std::sync::{Arc, Mutex};

pub struct Canvas {
    renderer: Arc<Mutex<Renderer>>,
}

impl Canvas {
    pub fn new(renderer: Arc<Mutex<Renderer>>) -> Self {
        Self { renderer }
    }

    pub fn size(&self) -> Vec2 {
        self.renderer.lock().unwrap().size()
    }

    pub fn draw_rect(&mut self, rect: &Rect, transform: &Transform, paint: &Paint) {
        let mut renderer_guard = self.renderer.lock().unwrap();
        renderer_guard.draw_commands.push(DrawCommand::FillRect {
            rect: *rect,
            transform: transform.to_mat3(),
            paint: *paint,
        });
    }

    pub fn draw_text(&mut self, layout: &TextLayout, transform: &Transform, paint: &Paint) {
        let mut renderer_guard = self.renderer.lock().unwrap();
        renderer_guard.draw_commands.push(DrawCommand::Text {
            layout: layout.clone(),
            transform: transform.to_mat3(),
            paint: *paint,
        });
    }
}
