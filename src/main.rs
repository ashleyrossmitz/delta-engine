// Test file.
// all main functions located in lib.rs, because Delta Engine is library

mod platform;

use std::time::{Duration, Instant};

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
    let dur = Duration::from_millis(17);

    let mut x = 0.00;
    let speed = 100.00;

    while window.is_open() {
        let frame_start = Instant::now();

        window.update();

        let time_2 = Instant::now();
        let fps_print_dur = (time_2 - time_1).as_secs_f64();

        let mut delta_time = (time_2 - time).as_secs_f64();

        if delta_time > 0.05 {
            delta_time = 0.05;
        }

        time = time_2;

        // игровой цикл
        if window.key_is_pressed(Key::Esc) {
            break;
        }

        if window.key_is_pressed(Key::D) {
            x += speed * delta_time;
        }

        if window.key_is_pressed(Key::A) {
            x -= speed * delta_time;
        }

        if fps_print_dur >= 1.0 {
            println!("Postion: {}", x);
            println!("FPS: {}", fps);
            fps = 0;
            time_1 = time_2;
        }

        fps += 1;

        let frame_time = frame_start.elapsed();
        if frame_time < dur {
            std::thread::sleep(dur - frame_time);
        }
    }
}
