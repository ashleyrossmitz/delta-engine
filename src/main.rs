mod engine;
mod platform;

use crate::engine::time::Time;
use crate::engine::renderer::Renderer;
use platform::input::Key;
use platform::window::Window;
use std::time::{Duration, Instant};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn main() {
    // Colors in HEX format
    let black_color = Renderer::rgb(0, 0, 0);
    let white_color = Renderer::rgb(255, 255, 255);

    // Creating a window and handling errors during creation
    let mut window = match Window::new(WIDTH, HEIGHT) {
        Ok(window) => window,
        Err(error) => {
            eprintln!("Window creation failed: {}", error);
            return;
        }
    };

    // Time
    let target_frame_time = Duration::from_secs_f64(1.0 / 60.0);
    let mut time = Time::new(target_frame_time);
    
    // Renderer
    let mut renderer = Renderer::new(black_color, WIDTH, HEIGHT);

    // Object parameters
    let speed = 500.00;
    let mut square_x = 375.00;
    let mut square_y = 275.00;
    let square_size = 50;

    // ---------- Game loop ----------
    while window.is_open() {
        let frame_start = Instant::now();

        // Input
        let mut direction_x: f64 = 0.0;
        let mut direction_y: f64 = 0.0;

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

        // Update coordinates
        let delta_time = Time::begin_frame(&mut time);

        let vector_length = (direction_x * direction_x + direction_y * direction_y).sqrt();

        if vector_length > 0.0 {
            direction_x = direction_x / vector_length;
            direction_y = direction_y / vector_length;
        }

        let move_x = speed * delta_time * direction_x;
        let move_y = speed * delta_time * direction_y;

        square_x = (square_x + move_x).clamp(0.0, (WIDTH - square_size) as f64);
        square_y = (square_y + move_y).clamp(0.0, (HEIGHT - square_size) as f64);

        // Show coordinates and FPS in terminal
        let now = Instant::now();
        let second_elapsed = (now - time.debug_start).as_secs_f64();

        if second_elapsed > 1.0 {
            print!("\x1B[2J\x1B[H");
            println!("xy: {:.2}, {:.2}",
                square_x + (square_size / 2) as f64,
                square_y + (square_size / 2) as f64
            );
            time.debug_start = now;
        }

        Time::show_fps(&mut time);

        // Render
        renderer.clear();
        renderer.draw_square(square_x, square_y, square_size, white_color);

        // Present
        window.update(WIDTH, HEIGHT, renderer.buffer());

        // Frame limit 60
        Time::frame_limit(&time, frame_start);
    }
}
