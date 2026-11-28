use astra_engine::text::font::Font;
use astra_engine::text::textbuffer::TextBuffer;
use astra_engine::window::WindowAttributes;
use astra_engine::{Application, Canvas, Color, Input, Paint, Transform, run_application};
use std::sync::{Arc, Mutex};

struct CodeEditor {
    pub primary_font: Arc<Mutex<Font>>,
    pub performance_buffer: TextBuffer,
}

impl CodeEditor {
    pub fn new() -> anyhow::Result<Self> {
        let primary_font = Arc::new(Mutex::new(
            Font::from_bytes(
                include_bytes!("../../../assets/fonts/JetBrainsMono/JetBrainsMono[wght].ttf")
                    .to_vec(),
                0,
            )
            .unwrap(),
        ));

        let mut performance_buffer = TextBuffer::new(primary_font.clone(), 18.0 * 2.0);
        performance_buffer.set_line_height(Some(performance_buffer.default_line_height() * 1.3))?;
        performance_buffer.set_weight(500);

        Ok(Self {
            primary_font,
            performance_buffer,
        })
    }

    fn update(
        &mut self,
        canvas: &mut Canvas,
        _input: &Input,
        delta_time: f64,
    ) -> anyhow::Result<()> {
        self.performance_buffer
            .set_text(format!("Frame: {:.2}ms", delta_time * 1000.0).as_str());

        canvas.draw_text(
            self.performance_buffer.get_layout()?,
            &Transform::default(),
            &Paint {
                color: Color::WHITE,
                texture_id: None,
            },
        );

        Ok(())
    }
}

fn main() {
    let mut app = Application::new(WindowAttributes::default().with_title("Code Editor"));
    app.set_continuous_rendering(true);
    app.set_clear_color(Color::from_rgb(24, 28, 36));

    let mut code_editor = CodeEditor::new().unwrap();

    app.set_update_callback(move |canvas, input, delta_time| {
        code_editor.update(canvas, input, delta_time)
    });

    run_application(app).expect("code editor event loop failed");
}
