mod platform;

use platform::window::create_window;

fn main() {
    let mut window: minifb::Window = create_window();

    while window.is_open() {
        window.update();
    }
}
