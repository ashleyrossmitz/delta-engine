mod app;
mod engine;
mod game;
mod physics;
mod platform;

fn main() {
    if let Err(error) = app::run() {
        eprintln!("Application error: {}", error);
    }
}