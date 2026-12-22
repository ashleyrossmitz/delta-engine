# Delta Engine

A simple 2D game engine. Designed for top-down games (especially RPGs and sandbox games).

## About

This is a pet project I'm using to learn Rust, so I don't think it should be taken too seriously.
BUT I think this project could turn into a decent, minimalist, console-style 2D game engine for indie games.

## Project structure

```
delta-engine/
├── src/
│   ├── main.rs
│   │
│   ├── engine/
│   │   ├── mod.rs
│   │   ├── renderer.rs
│   │   ├── time.rs
│   │   └── game_objects.rs
│   │
│   ├── platform/
│   │   ├── mod.rs
│   │   ├── input.rs
│   │   └── window.rs
│   │
│   └── physics/
│       ├── mod.rs
│       └── collider.rs
│
├── Cargo.toml
├── Cargo.lock
├── README.md
├── TODO.md
└── LICENSE
```