# Astra Engine

A 2D rendering and input engine, available as the `astra_engine` Rust library.

Add it to an application with:

```toml
[dependencies]
astra-engine = { path = "../astra-engine" }
```

Start the default engine window from the application entry point:

```rust
fn main() {
    astra_engine::run().expect("engine event loop failed");
}
```

Use `Application` and `run_application` to configure the frame callback, clear
color, and rendering mode before starting the event loop:

```rust
use astra_engine::window::WindowAttributes;
use astra_engine::{Application, Color, run_application};

fn main() {
    let mut app = Application::new(WindowAttributes::default().with_title("My App"));
    app.set_clear_color(Color::from_rgb(24, 28, 36));
    app.set_update_callback(|_canvas, _input, _delta_time| Ok(()));
    run_application(app).expect("engine event loop failed");
}
```

By default the event loop waits for input and redraws on demand. Enable
`set_continuous_rendering(true)` for animated applications.
`run_with_window_attributes` is a convenience for launching the default
application. Public rendering, input, text, texture, and resource-management
APIs are available from the crate root and their corresponding modules.