use crate::input::{Input, InputEvent};
use crate::resource_manager::ResourceManager;
use crate::texture::GpuTexture;
use crate::{Canvas, Color, Renderer, Time};
use anyhow::Context;
use glam::vec2;
use std::sync::{Arc, Mutex};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, Ime, MouseScrollDelta, StartCause, TouchPhase, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::PhysicalKey,
    window::{Window, WindowAttributes, WindowId},
};

type UpdateCallback = Box<dyn FnMut(&mut Canvas, &Input, f64) -> anyhow::Result<()>>;

pub struct Application {
    window: Option<Arc<Window>>,
    window_attributes: WindowAttributes,
    renderer: Option<Arc<Mutex<Renderer>>>,
    time: Time,
    input: Arc<Mutex<Input>>,
    canvas: Option<Canvas>,
    texture_manager: Arc<Mutex<ResourceManager<GpuTexture>>>,
    update_callback: UpdateCallback,
    clear_color: Color,
    continuous_rendering: bool,
    fatal_error: Option<anyhow::Error>,
}

impl ApplicationHandler for Application {
    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: StartCause) {
        self.input.lock().unwrap().begin_frame();
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        if let Err(error) = self.initialize(event_loop) {
            self.fatal_error = Some(error.context("initializing Astra application"));
            event_loop.exit();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.window.as_ref().is_none_or(|window| window.id() != id) {
            return;
        }

        let is_redraw = matches!(&event, WindowEvent::RedrawRequested);
        let is_close = matches!(&event, WindowEvent::CloseRequested);
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::Resized(size) => {
                if let Some(renderer) = &self.renderer {
                    renderer.lock().unwrap().resize(size.width, size.height);
                }
            }

            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    let input_event = match event.state {
                        ElementState::Pressed => InputEvent::KeyPressed {
                            key,
                            repeat: event.repeat,
                        },
                        ElementState::Released => InputEvent::KeyReleased { key },
                    };
                    self.input.lock().unwrap().update(&input_event);
                }

                if event.state == ElementState::Pressed {
                    if let Some(text) = event.text {
                        let mut input = self.input.lock().unwrap();
                        for character in text.chars() {
                            input.update(&InputEvent::TextInput { character });
                        }
                    }
                }
            }

            WindowEvent::Ime(Ime::Commit(text)) => {
                let mut input = self.input.lock().unwrap();
                for character in text.chars() {
                    input.update(&InputEvent::TextInput { character });
                }
            }

            WindowEvent::CursorMoved { position, .. } => {
                let position = vec2(position.x as f32, position.y as f32);
                let mut input = self.input.lock().unwrap();
                let delta = position - *input.mouse_position();
                input.update(&InputEvent::MouseMoved { position, delta });
            }

            WindowEvent::MouseInput { state, button, .. } => {
                let input_event = match state {
                    ElementState::Pressed => InputEvent::MouseButtonPressed { button },
                    ElementState::Released => InputEvent::MouseButtonReleased { button },
                };
                self.input.lock().unwrap().update(&input_event);
            }

            WindowEvent::MouseWheel { delta, .. } => {
                let delta = match delta {
                    MouseScrollDelta::LineDelta(x, y) => vec2(x * 40.0, y * 40.0),
                    MouseScrollDelta::PixelDelta(position) => {
                        vec2(position.x as f32, position.y as f32)
                    }
                };
                self.input
                    .lock()
                    .unwrap()
                    .update(&InputEvent::MouseWheel { delta });
            }

            WindowEvent::Touch(touch) => {
                let position = vec2(touch.location.x as f32, touch.location.y as f32);
                let input_event = match touch.phase {
                    TouchPhase::Started => InputEvent::TouchStarted {
                        id: touch.id,
                        position,
                    },
                    TouchPhase::Moved => InputEvent::TouchMoved {
                        id: touch.id,
                        position,
                    },
                    TouchPhase::Ended => InputEvent::TouchEnded { id: touch.id },
                    TouchPhase::Cancelled => InputEvent::TouchCancelled { id: touch.id },
                };
                self.input.lock().unwrap().update(&input_event);
            }

            WindowEvent::PinchGesture { delta, .. } => {
                self.input.lock().unwrap().update(&InputEvent::Pinch {
                    scale_delta: 1.0 + delta as f32,
                });
            }

            WindowEvent::PanGesture { delta, .. } => {
                self.input.lock().unwrap().update(&InputEvent::Pan {
                    delta: vec2(delta.x, delta.y),
                });
            }

            WindowEvent::RotationGesture { delta, .. } => {
                self.input.lock().unwrap().update(&InputEvent::Rotate {
                    delta_radians: delta.to_radians(),
                });
            }

            WindowEvent::DoubleTapGesture { .. } => {
                self.input.lock().unwrap().update(&InputEvent::DoubleTap);
            }

            WindowEvent::Focused(false) => self.input.lock().unwrap().reset(),

            WindowEvent::RedrawRequested => {
                if let Err(error) = self.update() {
                    self.fatal_error = Some(error.context("updating Astra application"));
                    event_loop.exit();
                }
            }

            _ => (),
        }

        if !is_redraw
            && !is_close
            && let Some(window) = &self.window
        {
            window.request_redraw();
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if self.continuous_rendering
            && let Some(window) = &self.window
        {
            window.request_redraw();
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.canvas = None;
        self.renderer = None;
        self.window = None;
        self.texture_manager = Arc::new(Mutex::new(ResourceManager::new()));
    }
}

impl Application {
    pub fn new(window_attributes: WindowAttributes) -> Self {
        Self {
            window: None,
            window_attributes,
            renderer: None,
            time: Time::new(),
            input: Arc::new(Mutex::new(Input::default())),
            canvas: None,
            texture_manager: Arc::new(Mutex::new(ResourceManager::new())),
            update_callback: Box::new(|_, _, _| Ok(())),
            clear_color: Color::from_rgb(30, 30, 34),
            continuous_rendering: false,
            fatal_error: None,
        }
    }

    pub fn set_update_callback(
        &mut self,
        callback: impl FnMut(&mut Canvas, &Input, f64) -> anyhow::Result<()> + 'static,
    ) {
        self.update_callback = Box::new(callback);
    }

    pub fn set_clear_color(&mut self, color: Color) {
        self.clear_color = color;
    }

    pub fn set_continuous_rendering(&mut self, enabled: bool) {
        self.continuous_rendering = enabled;
    }

    pub fn input(&self) -> Arc<Mutex<Input>> {
        self.input.clone()
    }

    pub fn canvas(&mut self) -> Option<&mut Canvas> {
        self.canvas.as_mut()
    }

    pub fn renderer(&self) -> Option<Arc<Mutex<Renderer>>> {
        self.renderer.clone()
    }

    pub fn window(&self) -> Option<&Window> {
        self.window.as_deref()
    }

    pub(crate) fn continuous_rendering(&self) -> bool {
        self.continuous_rendering
    }

    pub(crate) fn take_fatal_error(&mut self) -> Option<anyhow::Error> {
        self.fatal_error.take()
    }

    fn initialize(&mut self, event_loop: &ActiveEventLoop) -> anyhow::Result<()> {
        let window = Arc::new(
            event_loop
                .create_window(self.window_attributes.clone())
                .context("creating window")?,
        );
        window.set_ime_allowed(true);

        let renderer = Arc::new(Mutex::new(
            pollster::block_on(Renderer::new(window.clone(), self.texture_manager.clone()))
                .context("creating renderer")?,
        ));

        self.canvas = Some(Canvas::new(renderer.clone()));
        self.renderer = Some(renderer);
        self.window = Some(window.clone());
        window.request_redraw();
        Ok(())
    }

    fn update(&mut self) -> anyhow::Result<()> {
        self.time.update();

        let delta_time = self.time.delta_time();
        if let Some(canvas) = self.canvas.as_mut() {
            let input = self.input.lock().unwrap();
            (self.update_callback)(canvas, &input, delta_time)?;

            if let Some(renderer) = &self.renderer {
                let mut renderer = renderer.lock().unwrap();
                renderer.update_camera_behavior(&input);
                renderer.render(&self.clear_color)?;
            }
        }

        Ok(())
    }
}
