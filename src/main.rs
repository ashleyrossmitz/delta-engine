mod engine;
mod platform;

use platform::input::Key;
use platform::window::Window;
use std::time::{Duration, Instant};

use crate::engine::time::Time;

fn main() {
    // Creating a window and handling errors during creation
    let mut window = match Window::new() {
        Ok(window) => window,
        Err(error) => {
            eprintln!("Window creation failed: {}", error);
            return;
        }
    };

    // Time-related variables
    let mut second_start = Instant::now();
    let mut previous_frame_start = second_start;
    let mut fps_count = 0;
    let target_frame_time = Duration::from_millis(17);

    let mut time = Time::new(target_frame_time);

    // Parameters of a fictional object
    let mut x = 0.00;
    let speed = 100.00;

    // ---------- Game loop ----------
    while window.is_open() {
        let frame_start = Instant::now();

        // 1. Handling system events
        window.update();

        // 2. Calculating delta_time
        let now = Instant::now();
        let second_elapsed = (now - second_start).as_secs_f64();
        let mut delta_time = (now - previous_frame_start).as_secs_f64();

        if delta_time > 0.05 {
            delta_time = 0.05;
        }

        previous_frame_start = now;

        // 3. Processing user input
        if window.is_key_down(Key::Esc) {
            break;
        }

        if window.is_key_down(Key::D) {
            x += speed * delta_time;
        }

        if window.is_key_down(Key::A) {
            x -= speed * delta_time;
        }

        // 4. Outputting FPS to the console
        if second_elapsed >= 1.0 {
            println!("Postion: {}", x);
            println!("FPS: {}", fps_count);
            fps_count = 0;
            second_start = now;
        }

        fps_count += 1;

        // 5. Limiting the frame rate to ~60 (58) FPS — 17 ms per frame
        let frame_work_duration = frame_start.elapsed();
        if frame_work_duration < target_frame_time {
            std::thread::sleep(target_frame_time - frame_work_duration);
        }
    }
}
