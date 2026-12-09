mod platform;

use platform::window::create_window;

fn main() {
    // game loop here

    // This is put in game_loop.rs
    let mut window = match create_window() {
        Ok(window) => window,
        Err(error) => {
            eprintln!("Window creation failed: {}", error);
            return;
        }
    };

    while window.is_open() {
        window.update();
    }
}
