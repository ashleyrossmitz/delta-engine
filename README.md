# Delta Engine

A simple 2D game engine. Designed for top-down games (especially RPGs and sandbox games).

## About

This is a pet project I'm using to learn Rust, so I don't think it should be taken too seriously.
BUT I think this project could turn into a decent, minimalist, console-style 2D game engine for indie games.

## Project structure

```
delta-engine/
|
├── src/
|    ├── main.rs         # Application entry point
|    └── platform
|         ├── mod.rs
|         ├── input.rs
│         └── window.rs
|
├── .gitignore
├── Cargo.toml           # Project configuration
├── Cargo.lock           # Dependency lockfile
├── LICENSE
└── README.md            # Project documentation (this is file)
```

## TODO
- [x] Create window
- [x] Add error handing for window_create() in main()
- [x] Write an FPS counter
- [x] Add `delta_time` to the FPS counter so that object speed does not depend on the PC
- [x] Write a game loop
- [ ] Write a handler for system events
- [ ] Framebuffer (pixel array, RGB, index, coordinates)
- [ ] Primitive graphics
- [ ] Separate: Input, Update and Render
- [ ] Define the `platform`'s responsibility
- [ ] Improve README