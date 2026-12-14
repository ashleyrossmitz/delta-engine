pub enum Key {
    A,
    D,
    Esc,
}

pub(crate) fn convert_key(key: Key) -> minifb::Key {
    match key {
        Key::A => minifb::Key::A,
        Key::D => minifb::Key::D,
        Key::Esc => minifb::Key::Escape,
    }
}
