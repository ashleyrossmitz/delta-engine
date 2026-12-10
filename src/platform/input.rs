pub enum Key {
    W,
    A,
    S,
    D,
    Space,
    Esc,
}

pub(crate) fn convert_key(key: Key) -> minifb::Key {
    match key {
        Key::W => minifb::Key::W,
        Key::A => minifb::Key::A,
        Key::S => minifb::Key::S,
        Key::D => minifb::Key::D,
        Key::Space => minifb::Key::Space,
        Key::Esc => minifb::Key::Escape,
    }
}
