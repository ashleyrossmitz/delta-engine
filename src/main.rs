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
        buffer.fill(rgb(175, 238, 238));

        for py in square_y as usize..square_y as usize + square_size {
            for px in square_x as usize..square_x as usize + square_size {
                buffer[py * WIDTH + px] = 0xD2691E;
            }
        }

        window.update(WIDTH, HEIGHT, buffer);

        let delta_time = Time::begin_frame(&mut time);
        let pixel_move = speed * delta_time;

        // --------- Processing user input ----------
        if window.is_key_down(Key::Esc) {
            break;
        }

        if window.is_key_down(Key::W) && square_y - pixel_move >= 0.0 {
            let distance_left = square_y - pixel_move;
            if distance_left < pixel_move {
                square_y -= pixel_move + distance_left;
            } else {
                square_y -= pixel_move;
            }
        }

        if window.is_key_down(Key::A) && square_x - pixel_move >= 0.0 {
            let distance_left = square_x - pixel_move;
            if distance_left < pixel_move {
                square_x -= pixel_move + distance_left;
            } else {
                square_x -= pixel_move;
            }
            
        }

        if window.is_key_down(Key::S)
            && (square_y + square_size as f64) + pixel_move < HEIGHT as f64
        {
            let distance_left = HEIGHT as f64 - ((square_y + square_size as f64) + pixel_move);
            if distance_left < pixel_move {
                square_y += pixel_move + distance_left;
            } else {
                square_y += pixel_move;
            }
        }

        if window.is_key_down(Key::D) && (square_x + square_size as f64) + pixel_move < WIDTH as f64 {
            let distance_left = WIDTH as f64 - ((square_x + square_size as f64) + pixel_move);
            if distance_left < pixel_move {
                square_x += pixel_move + distance_left;
            } else {
                square_x += pixel_move;
            }
        }

        let now = Instant::now();
        let second_elapsed = (now - time.second_start).as_secs_f64();

        if second_elapsed > 1.0 {
            println!("xy: {}, {}", square_x, square_y);
        }

        Time::show_fps(&mut time);
        Time::frame_limit(&time, frame_start);
    }
}
