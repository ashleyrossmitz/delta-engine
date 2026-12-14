mod engine;
mod platform;

use crate::engine::time::Time;
use platform::input::Key;
use platform::window::Window;
use std::time::{Duration, Instant};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    let (r, g, b) = (r as u32, g as u32, b as u32);
    (r << 16) | (g << 8) | b
}

fn main() {
    // Creating a window and handling errors during creation
    let mut window = match Window::new(WIDTH, HEIGHT) {
        Ok(window) => window,
        Err(error) => {
            eprintln!("Window creation failed: {}", error);
            return;
        }
    };

    let target_frame_time = Duration::from_millis(17);
    let mut time = Time::new(target_frame_time);

    // Parameters of a fictional object
    let mut x = 0.00;
    let speed = 100.00;

    // ---------- Game loop ----------
    while window.is_open() {
        let frame_start = Instant::now();

        window.update(WIDTH, HEIGHT, rgb(175, 238, 238));

        let delta_time = Time::begin_frame(&mut time);

        // --------- Processing user input ----------
        if window.is_key_down(Key::Esc) {
            break;
        }

        if window.is_key_down(Key::D) {
            x += speed * delta_time;
        }

        if window.is_key_down(Key::A) {
            x -= speed * delta_time;
        }

        let now = Instant::now();
        let second_elapsed = (now - time.second_start).as_secs_f64();

        if second_elapsed > 1.0 {
            println!("X position: {:.2}", x);
        }

        Time::show_fps(&mut time);
        Time::frame_limit(&time, frame_start);
    }
}
