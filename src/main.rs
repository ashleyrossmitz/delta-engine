use minifb::{Window, WindowOptions};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

// Make color
fn rgb(red: u8, green: u8, blue: u8) -> u32 {
    ((red as u32) << 16) | ((green as u32) << 8) | (blue as u32)
}

fn main() {
    // Create window
    let mut window = Window::new("Game Engine", 800, 600, WindowOptions::default()).unwrap();

    // Pixel array (framebuffer)
    // buffer - one pixel
    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];

    // Pixel coordinates
    let x = 50;
    let y = 50;

    // Array index = y * WIDTH + x
    let index = y * WIDTH + x;
    buffer[index] = rgb(0, 0, 0);

    // Main loop
    while window.is_open() {
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
        window.update();
    }
}
