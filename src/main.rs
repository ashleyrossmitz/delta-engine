// Test file.
// all main functions located in lib.rs, brcouse Delta Engine is library

mod platform;

use platform::input::Key;
use platform::window::Window;

fn main() {
    // game loop here

    // This is put in game_loop.rs
    let mut window = match Window::new() {
        Ok(window) => window,
        Err(error) => {
            eprintln!("Window creation failed: {}", error);
            return;
        }
    };

    while window.is_open() {
        if Window::key_is_pressed(&window, Key::Esc) {
            return;
        }
        window.update();
    }
}
