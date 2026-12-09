use minifb::{Window, WindowOptions};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

pub struct ObjWindow {
    window: Window,
}

impl ObjWindow {
    pub fn new() -> Result<Self, minifb::Error> {
        let options = WindowOptions {
            resize: true,
            title: true,
            ..WindowOptions::default()
        };

        let window = Window::new("Delta Engine", WIDTH, HEIGHT, options)?;

        Ok(Self { window })
    }

    pub fn is_open(&self) -> bool {
        self.window.is_open()
    }

    pub fn update(&mut self) {
        self.window.update();
    }
}
