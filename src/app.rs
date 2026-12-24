use rand::RngExt;
use std::time::{Duration, Instant};
use crate::physics::collider::Collider;
use crate::platform::window::Window;
use crate::platform::input::Key;
use crate::engine::renderer::Renderer;
use crate::engine::time::Time;
use crate::engine::game_objects::{Player, Coin, CoinManager};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

pub(crate) fn run() -> Result<(), minifb::Error> {
    let mut rng = rand::rng();

    // Colors in HEX format
    let background_color = Renderer::rgb(22, 25, 26);
    let player_color = Renderer::rgb(200, 40, 0);
    let coin_color = Renderer::rgb(182, 242, 99);

    // init window
    let mut window = match Window::new(WIDTH, HEIGHT) {
        Ok(window) => window,
        Err(error) => {
            eprintln!("Window creation failed: {}", error);
            return Err(error);
        }
    };

    // Time
    let target_frame_time = Duration::from_secs_f64(1.0 / 60.0);
    let mut time = Time::new(target_frame_time);

    // Game Objects
    let mut player = Player::new(375.0, 275.0, 500.0, 75);
    let mut coin_manager = CoinManager::new();
    let coins_size = 25;

    // Renderer
    let mut renderer = Renderer::new(background_color, WIDTH, HEIGHT);

    // game loop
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

        let move_x = player.speed * delta_time * direction_x;
        let move_y = player.speed * delta_time * direction_y;

        player.x = (player.x + move_x).clamp(0.0, (WIDTH - player.size) as f64);
        player.y = (player.y + move_y).clamp(0.0, (HEIGHT - player.size) as f64);

        if coin_manager.coins.is_empty() {
            let coin_x = rng.random_range(1..=WIDTH-coins_size);
            let coin_y = rng.random_range(1..=HEIGHT-coins_size);

            let coin = Coin::new(coin_x as f64, coin_y as f64, coins_size);
            coin_manager.add_coin(coin);
        }

        let (coin_x, coin_y, coin_size): (f64, f64, usize);

        let last_coin = coin_manager.coins.last();

        let coin = match last_coin {
            Some(value) => {
                coin_x = value.x;
                coin_y = value.y;
                coin_size = value.size;
                value
            }
            None => {
                eprintln!("Coin not found!");
                continue;
            }
        };

        let player_collision = Collider::new(player.x, player.y, player.size as f64);
        let coin_collision = Collider::new(coin.x, coin.y, coin.size as f64);

        // check collision
        if player_collision.intersects(&coin_collision) {
            player.coin_count += 1;
            coin_manager.coins.pop();
        }

        // Show coordinates and FPS in terminal
        let now = Instant::now();
        let second_elapsed = (now - time.debug_start).as_secs_f64();

        if second_elapsed > 1.0 {
            print!("\x1B[2J\x1B[H");
            println!("xy: {:.2}, {:.2}",
                player.x + (player.size as f64 / 2.0),
                player.y + (player.size as f64 / 2.0)
            );
            println!("Coins: {}", player.coin_count);
            time.debug_start = now;
        }

        Time::show_fps(&mut time);

        // Render
        renderer.clear();
        renderer.draw_square(coin_x, coin_y, coin_size, coin_color);
        renderer.draw_square(player.x, player.y, player.size, player_color);

        // Present
        window.update(WIDTH, HEIGHT, renderer.buffer());
        
        // Frame limit 60
        Time::frame_limit(&time, frame_start);
    }

    Ok(())
}