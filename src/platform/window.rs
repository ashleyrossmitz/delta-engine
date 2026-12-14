use crate::platform::input;
use minifb::WindowOptions;

pub struct Window {
    window: minifb::Window,
}

impl Window {
    pub fn new(width: usize, height: usize) -> Result<Self, minifb::Error> {
        let options = WindowOptions {
            resize: true,
            title: true,
            ..WindowOptions::default()
        };

        let window = minifb::Window::new("Delta Engine", width, height, options)?;

        Ok(Self { window })
    }

    pub fn is_open(&self) -> bool {
        self.window.is_open()
    }

    pub fn update(&mut self, width: usize, height: usize, color: u32) {
        let buffer: Vec<u32> = vec![color; width * height];

        self.window
            .update_with_buffer(&buffer, width, height)
            .unwrap();
    }

    pub fn is_key_down(&self, key: input::Key) -> bool {
        let key = input::convert_key(key);

        self.window.is_key_down(key)
    }
}
