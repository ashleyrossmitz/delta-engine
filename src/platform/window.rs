use minifb::{Window, WindowOptions};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

pub fn create_window() -> Result<Window, minifb::Error> {
    let options = WindowOptions {
        resize: true,
        title: true,
        ..WindowOptions::default()
    };

    let window = Window::new("Delta Engine", WIDTH, HEIGHT, options)?;

    Ok(window)
}
