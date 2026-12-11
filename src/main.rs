// Test file.
// all main functions located in lib.rs, brcouse Delta Engine is library

mod platform;

use std::time::Instant;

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

    let mut time_1 = Instant::now();
    let mut time = time_1;
    let mut fps = 0;

    while window.is_open() {
        if window.key_is_pressed(Key::Esc) {
            break;
        }
        window.update();

        let time_2 = Instant::now();
        let duration = (time_2 - time_1).as_secs_f64();

        let delta_time = (time_2 - time).as_secs_f64();
        time = time_2;

        if duration >= 1.0 {
            println!("FPS: {}", fps);
            fps = 0;
            time_1 = time_2;
        }

        fps += 1;
    }
}
