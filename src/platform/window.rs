use crate::platform::input;
use minifb::WindowOptions;

pub struct Window {
    window: minifb::Window,
}

impl Window {
    pub(crate) fn new(width: usize, height: usize) -> Result<Self, minifb::Error> {
        let options = WindowOptions {
            resize: true,
            title: true,
            ..WindowOptions::default()
        };

        let window = minifb::Window::new("Delta Engine", width, height, options)?;

        Ok(Self { window })
    }

    pub(crate) fn is_open(&self) -> bool {
        self.window.is_open()
    }

    pub(crate) fn update(&mut self, width: usize, height: usize, buffer: &[u32]) {
        self.window
            .update_with_buffer(&buffer, width, height)
            .unwrap();
    }

    pub(crate) fn is_key_down(&self, key: input::Key) -> bool {
        let key = input::convert_key(key);

        self.window.is_key_down(key)
    }
}
