use astra_engine::dpi::LogicalSize;
use astra_engine::glam::{Vec2, vec2};
use astra_engine::keyboard::KeyCode;
use astra_engine::text::font::Font;
use astra_engine::text::textbuffer::TextBuffer;
use astra_engine::window::WindowAttributes;
use astra_engine::{Application, Canvas, Color, Input, Paint, Rect, Transform, run_application};
use std::sync::{Arc, Mutex};

const DISPLAY_SCALE: f32 = 2.0;
const TEXT_SIZE_SCALE: f32 = 1.25;

struct CodeEditor {
    pub primary_font: Arc<Mutex<Font>>,
    lines: Vec<String>,
    cursor_row: usize,
    cursor_col: usize,
    scroll_row: usize,
    caret_visible: bool,
    caret_clock: f64,
    smoothed_frame_time: f64,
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

        let sample = include_str!("main.rs");

        Ok(Self {
            primary_font,
            lines: sample.lines().map(str::to_string).collect(),
            cursor_row: 0,
            cursor_col: 0,
            scroll_row: 0,
            caret_visible: true,
            caret_clock: 0.0,
            smoothed_frame_time: 1.0 / 60.0,
        })
    }

    fn rect(
        canvas: &mut Canvas,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        color: Color,
    ) {
        canvas.draw_rect(
            &Rect {
                width: width * DISPLAY_SCALE,
                height: height * DISPLAY_SCALE,
                corner_radius: [radius * DISPLAY_SCALE; 4],
            },
            &Transform {
                position: vec2(x, y) * DISPLAY_SCALE,
                rotation: 0.0,
                scale: Vec2::ONE,
            },
            &Paint {
                color,
                texture_id: None,
            },
        );
    }

    fn text(
        canvas: &mut Canvas,
        font: Arc<Mutex<Font>>,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
        weight: u16,
    ) -> anyhow::Result<f32> {
        let mut buffer = TextBuffer::new(font, size * DISPLAY_SCALE * TEXT_SIZE_SCALE);
        buffer.set_line_height(Some(buffer.default_line_height() * 1.12))?;
        buffer.set_weight(weight);
        buffer.set_text(text);
        let layout = buffer.get_layout()?.clone();
        let width = layout.width;
        canvas.draw_text(
            &layout,
            &Transform {
                position: vec2(x, y) * DISPLAY_SCALE,
                rotation: 0.0,
                scale: Vec2::ONE,
            },
            &Paint {
                color,
                texture_id: None,
            },
        );
        Ok(width / DISPLAY_SCALE)
    }

    fn handle_input(&mut self, input: &Input) {
        for character in input.text_input() {
            let line = &mut self.lines[self.cursor_row];
            if *character == '\n' || *character == '\r' {
                continue;
            } else if !character.is_control() {
                line.insert(self.cursor_col, *character);
                self.cursor_col += character.len_utf8();
            }
        }

        if input.is_key_pressed_or_repeated(KeyCode::Backspace) {
            if self.cursor_col > 0 {
                let previous = self.lines[self.cursor_row]
                    .char_indices()
                    .take_while(|(index, _)| *index < self.cursor_col)
                    .last()
                    .map(|(index, _)| index);
                if let Some(index) = previous {
                    self.lines[self.cursor_row].remove(index);
                    self.cursor_col = index;
                }
            } else if self.cursor_row > 0 {
                let line = self.lines.remove(self.cursor_row);
                self.cursor_row -= 1;
                self.cursor_col = self.lines[self.cursor_row].len();
                self.lines[self.cursor_row].push_str(&line);
            }
        }
        if input.is_key_pressed(KeyCode::Enter) {
            let remainder = self.lines[self.cursor_row][self.cursor_col..].to_string();
            self.lines[self.cursor_row].truncate(self.cursor_col);
            self.cursor_row += 1;
            self.lines.insert(self.cursor_row, remainder);
            self.cursor_col = 0;
        }
        if input.is_key_pressed_or_repeated(KeyCode::ArrowLeft) {
            self.cursor_col = self.cursor_col.saturating_sub(1);
        }
        if input.is_key_pressed_or_repeated(KeyCode::ArrowRight) {
            self.cursor_col = (self.cursor_col + 1).min(self.lines[self.cursor_row].len());
        }
        if input.is_key_pressed_or_repeated(KeyCode::ArrowUp) {
            self.cursor_row = self.cursor_row.saturating_sub(1);
            self.cursor_col = self.cursor_col.min(self.lines[self.cursor_row].len());
        }
        if input.is_key_pressed_or_repeated(KeyCode::ArrowDown) {
            self.cursor_row = (self.cursor_row + 1).min(self.lines.len() - 1);
            self.cursor_col = self.cursor_col.min(self.lines[self.cursor_row].len());
        }
        if input.is_key_pressed(KeyCode::Home) {
            self.cursor_col = 0;
        }
        if input.is_key_pressed(KeyCode::End) {
            self.cursor_col = self.lines[self.cursor_row].len();
        }
        if input.scroll_delta().y != 0.0 {
            if input.scroll_delta().y > 0.0 {
                self.scroll_row = self.scroll_row.saturating_sub(3);
            } else {
                self.scroll_row = (self.scroll_row + 3).min(self.lines.len().saturating_sub(1));
            }
        }
        if self.cursor_row < self.scroll_row {
            self.scroll_row = self.cursor_row;
        } else if self.cursor_row >= self.scroll_row + 24 {
            self.scroll_row = self.cursor_row.saturating_sub(23);
        }
    }

    fn syntax_color(line: &str) -> Vec<(String, Color)> {
        const KEYWORDS: [&str; 14] = [
            "use", "fn", "let", "mut", "for", "in", "match", "pub", "struct", "impl", "if", "else",
            "return", "const",
        ];
        let mut segments = Vec::new();
        let mut start = 0;
        let mut chars = line.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            if c.is_whitespace() {
                if start < i {
                    let word = &line[start..i];
                    let color = if KEYWORDS.contains(&word) {
                        Color::from_rgb(197, 134, 192)
                    } else if word.parse::<f64>().is_ok() {
                        Color::from_rgb(181, 206, 168)
                    } else {
                        Color::from_rgb(220, 220, 220)
                    };
                    segments.push((word.to_string(), color));
                }
                let punctuation = if c == '/' {
                    let rest: String = chars.clone().map(|(_, ch)| ch).collect();
                    if rest.starts_with('/') {
                        rest
                    } else {
                        c.to_string()
                    }
                } else {
                    c.to_string()
                };
                let color = if punctuation.starts_with("//") {
                    Color::from_rgb(106, 153, 85)
                } else if punctuation.contains('"') {
                    Color::from_rgb(206, 145, 120)
                } else {
                    Color::from_rgb(155, 155, 155)
                };
                segments.push((punctuation, color));
                if c == '/' && line[i..].starts_with("//") {
                    break;
                }
                start = i + c.len_utf8();
            }
        }
        if start < line.len() {
            let word = &line[start..];
            segments.push((word.to_string(), Color::from_rgb(220, 220, 220)));
        }
        segments
    }

    fn update(
        &mut self,
        canvas: &mut Canvas,
        input: &Input,
        delta_time: f64,
    ) -> anyhow::Result<()> {
        self.handle_input(input);
        self.caret_clock += delta_time;
        if delta_time.is_finite() && delta_time > 0.0 {
            self.smoothed_frame_time = self.smoothed_frame_time * 0.9 + delta_time * 0.1;
        }
        if self.caret_clock >= 0.55 {
            self.caret_clock = 0.0;
            self.caret_visible = !self.caret_visible;
        }

        let panel = Color::from_rgb(30, 30, 32);
        let editor = Color::from_rgb(24, 24, 26);
        let muted = Color::from_rgb(170, 170, 174);
        let size = canvas.size();
        let width = size.x / DISPLAY_SCALE;
        let height = size.y / DISPLAY_SCALE;
        let status_y = height - 24.0;

        Self::rect(canvas, 0.0, 0.0, 54.0, height, 0.0, panel);
        Self::rect(canvas, 54.0, 0.0, 220.0, height, 0.0, panel);
        Self::rect(canvas, 274.0, 0.0, width - 274.0, height, 0.0, editor);
        Self::rect(
            canvas,
            274.0,
            0.0,
            width - 274.0,
            38.0,
            0.0,
            Color::from_rgb(31, 31, 33),
        );

        // Activity rail
        for (i, label) in ["⌕", "◎", "◇", "⌘", "⚙"].iter().enumerate() {
            let y = 26.0 + i as f32 * 52.0;
            if i == 0 {
                Self::rect(
                    canvas,
                    0.0,
                    y - 8.0,
                    54.0,
                    42.0,
                    0.0,
                    Color::from_rgb(42, 42, 45),
                );
            }
            Self::text(
                canvas,
                self.primary_font.clone(),
                label,
                18.0,
                y,
                18.0,
                if i == 0 { Color::WHITE } else { muted },
                600,
            )?;
        }

        // Explorer
        Self::text(
            canvas,
            self.primary_font.clone(),
            "EXPLORER",
            72.0,
            15.0,
            12.0,
            muted,
            700,
        )?;
        Self::text(
            canvas,
            self.primary_font.clone(),
            "⌄  ASTRA-ENGINE",
            66.0,
            47.0,
            13.0,
            Color::from_rgb(220, 220, 223),
            700,
        )?;
        let files = [
            ("  src", "▾"),
            ("    main.rs", "●"),
            ("    lib.rs", " "),
            ("    renderer.rs", " "),
            ("  Cargo.toml", " "),
            ("  assets", "▸"),
        ];
        for (i, (name, mark)) in files.iter().enumerate() {
            let y = 78.0 + i as f32 * 28.0;
            if i == 1 {
                Self::rect(
                    canvas,
                    54.0,
                    y - 5.0,
                    220.0,
                    30.0,
                    0.0,
                    Color::from_rgb(38, 38, 41),
                );
            }
            let color = if i == 1 {
                Color::from_rgb(238, 238, 240)
            } else {
                muted
            };
            Self::text(
                canvas,
                self.primary_font.clone(),
                name,
                72.0,
                y,
                13.0,
                color,
                400,
            )?;
            if !mark.trim().is_empty() {
                Self::text(
                    canvas,
                    self.primary_font.clone(),
                    mark,
                    248.0,
                    y,
                    10.0,
                    Color::from_rgb(108, 180, 238),
                    600,
                )?;
            }
        }

        // Tab and breadcrumb
        Self::rect(canvas, 274.0, 0.0, 180.0, 38.0, 0.0, editor);
        Self::rect(
            canvas,
            274.0,
            36.0,
            180.0,
            2.0,
            0.0,
            Color::from_rgb(154, 119, 255),
        );
        Self::text(
            canvas,
            self.primary_font.clone(),
            "main.rs",
            294.0,
            10.0,
            13.0,
            Color::from_rgb(235, 235, 238),
            500,
        )?;
        Self::text(
            canvas,
            self.primary_font.clone(),
            "src  ›  main.rs",
            294.0,
            44.0,
            12.0,
            muted,
            400,
        )?;

        // Editor
        let code_y = 74.0;
        let line_height = 24.0;
        let gutter_width = 54.0;
        let visible_rows = ((status_y - code_y) / line_height).ceil().max(1.0) as usize;
        for row in 0..visible_rows {
            let line_index = self.scroll_row + row;
            let y = code_y + row as f32 * line_height;
            if line_index >= self.lines.len() {
                break;
            }
            if line_index == self.cursor_row {
                Self::rect(
                    canvas,
                    274.0,
                    y - 2.0,
                    width - 274.0,
                    24.0,
                    0.0,
                    Color::from_rgb(36, 36, 39),
                );
            }
            Self::text(
                canvas,
                self.primary_font.clone(),
                &(line_index + 1).to_string(),
                292.0,
                y,
                13.0,
                if line_index == self.cursor_row {
                    Color::from_rgb(190, 190, 194)
                } else {
                    Color::from_rgb(96, 96, 102)
                },
                400,
            )?;

            let line = &self.lines[line_index];
            let mut x = 274.0 + gutter_width;
            for (segment, color) in Self::syntax_color(line) {
                let width = Self::text(
                    canvas,
                    self.primary_font.clone(),
                    &segment,
                    x,
                    y,
                    13.0,
                    color,
                    400,
                )?;
                x += width.max(segment.len() as f32 * 7.8);
            }

            if line_index == self.cursor_row && self.caret_visible {
                let prefix = &line[..self.cursor_col.min(line.len())];
                let caret_x =
                    274.0 + gutter_width + prefix.len().min(160) as f32 * 7.8 * TEXT_SIZE_SCALE;
                Self::rect(
                    canvas,
                    caret_x,
                    y - 1.0,
                    2.0,
                    22.0,
                    0.0,
                    Color::from_rgb(220, 220, 220),
                );
            }
        }

        // Status bar
        Self::rect(
            canvas,
            0.0,
            status_y,
            width,
            24.0,
            0.0,
            Color::from_rgb(45, 45, 48),
        );
        Self::text(
            canvas,
            self.primary_font.clone(),
            "◆  main*",
            12.0,
            status_y + 3.0,
            11.0,
            Color::from_rgb(200, 200, 204),
            600,
        )?;
        let location = format!("Ln {}, Col {}", self.cursor_row + 1, self.cursor_col + 1);
        Self::text(
            canvas,
            self.primary_font.clone(),
            &location,
            width - 520.0,
            status_y + 3.0,
            11.0,
            muted,
            400,
        )?;
        Self::text(
            canvas,
            self.primary_font.clone(),
            "Spaces: 4",
            width - 390.0,
            status_y + 3.0,
            11.0,
            muted,
            400,
        )?;
        Self::text(
            canvas,
            self.primary_font.clone(),
            "UTF-8  Rust",
            width - 280.0,
            status_y + 3.0,
            11.0,
            muted,
            400,
        )?;
        let fps = 1.0 / self.smoothed_frame_time.max(f64::EPSILON);
        let performance = format!("{fps:.0} FPS | {:.1} ms", self.smoothed_frame_time * 1000.0);
        Self::text(
            canvas,
            self.primary_font.clone(),
            &performance,
            width - 190.0,
            status_y + 3.0,
            11.0,
            Color::from_rgb(181, 206, 168),
            500,
        )?;

        Ok(())
    }
}

fn main() {
    let mut app = Application::new(
        WindowAttributes::default()
            .with_title("Astra Studio")
            .with_min_inner_size(LogicalSize::new(900.0, 600.0))
            .with_maximized(true),
    );
    app.set_continuous_rendering(true);
    app.set_clear_color(Color::from_rgb(24, 28, 36));

    let mut code_editor = CodeEditor::new().unwrap();

    app.set_update_callback(move |canvas, input, delta_time| {
        code_editor.update(canvas, input, delta_time)
    });

    run_application(app).expect("code editor event loop failed");
}
