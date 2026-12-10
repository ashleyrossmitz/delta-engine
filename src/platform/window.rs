use crate::platform::input;
use minifb::WindowOptions;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

pub struct Window {
    window: minifb::Window,
}

impl Window {
    pub fn new() -> Result<Self, minifb::Error> {
        let options = WindowOptions {
            resize: true,
            title: true,
            ..WindowOptions::default()
        };

        let window = minifb::Window::new("Delta Engine", WIDTH, HEIGHT, options)?;

        Ok(Self { window })
    }

    pub fn is_open(&self) -> bool {
        self.window.is_open()
    }

    pub fn update(&mut self) {
        self.window.update();
    }

    pub fn key_is_pressed(&self, key: input::Key) -> bool {
        let key = input::convert_key(key);

        self.window.is_key_down(key)
    }
}
