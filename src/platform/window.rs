use minifb::{Window, WindowOptions};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

pub fn create_window() -> Window {
    Window::new("Delta Engine", WIDTH, HEIGHT, WindowOptions::default()).unwrap()
}
