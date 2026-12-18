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
    let speed = 500.00;

    let mut square_x = 0.00;
    let mut square_y = 250.00;
    let square_size = 50;

    // ---------- Game loop ----------
    while window.is_open() {
        let frame_start = Instant::now();

        let mut buffer: Vec<u32> = vec![rgb(175, 238, 238); WIDTH * HEIGHT];

        for py in square_y as usize..square_y as usize + square_size {
            for px in square_x as usize..square_x as usize + square_size {
                buffer[py * WIDTH + px] = 0xD2691E;
            }
        }

        window.update(WIDTH, HEIGHT, buffer);

        let mut direction_x: f64 = 0.0;
        let mut direction_y: f64 = 0.0;

        let delta_time = Time::begin_frame(&mut time);

        // --------- Processing user input ----------
        if window.is_key_down(Key::Esc) {
            break;
        }

        if window.is_key_down(Key::W) {
            direction_y = -1.0;
        }

        if window.is_key_down(Key::A) {
            direction_x = -1.0;
        }

        if window.is_key_down(Key::S) {
            direction_y = 1.0;
        }

        if window.is_key_down(Key::D) {
            direction_x = 1.0;
        }

        // --------- Change in Coordinates ----------

        let vector_length = (direction_x * direction_x + direction_y * direction_y).sqrt();

        if vector_length > 0.0 {
            direction_x = direction_x / vector_length;
            direction_y = direction_y / vector_length;
        }

        let move_x = speed * delta_time * direction_x;
        let move_y = speed * delta_time * direction_y;

        square_x = (square_x + move_x).clamp(0.0, (WIDTH - square_size) as f64);
        square_y = (square_y + move_y).clamp(0.0, (HEIGHT - square_size) as f64);

        // -------------------------------------------
        let now = Instant::now();
        let second_elapsed = (now - time.second_start).as_secs_f64();

        if second_elapsed > 1.0 {
            print!("\x1B[2J\x1B[H");
            println!("xy: {:.2}, {:.2}",
                square_x + (square_size / 2) as f64,
                square_y + (square_size / 2) as f64
            );
        }

        Time::show_fps(&mut time);
        Time::frame_limit(&time, frame_start);
    }
}
