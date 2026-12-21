# Render

- [x] add the display of a square in the window
- [x] make the square move using WASD (game loop)
- [x] set window boundaries so that the object cannot move beyond them
- [x] fix a bug that causes the program to crash when an object moves past the bottom edge of the window
- [x] fix a bug: when touching the window boundary, there is a gap between that boundary and the square.
- [x] fix a bug where movement speed when moving diagonally is 1.41 times higher
- [x] separate the rendering logic into a distinct module, apart from the core application logic

## GameObject's

- [x] add the game_objects module
- [x] add a Player structure and define a creation function for it
- [x] add a coin that, upon contact, resets the coin counter to 1
- [ ] create a coin as a separate structure within game_objects
- [ ] create separate collisions for each object
- [ ] separate the logic for detecting object collisions into a distinct function/module
- [ ] make the coin spawn randomly
- [ ] ensure that upon contact with a coin, the counter increases by one and the coin itself teleports to new coordinates
- [ ] split everything into modules

## Graphics & Rendering

...

## Input System

...

## Physics Engine

...

## Scene System

...