mod platform;

use platform::window::create_window;

fn main() {
    // game loop here

    // This is put in game_loop.rs
    let mut window = create_window();

    while window.is_open() {
        window.update();
    }
}
