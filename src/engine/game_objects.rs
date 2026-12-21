pub(crate) struct Player {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) speed: f64,
    pub(crate) size: usize
}

impl Player {
    pub(crate) fn new(x: f64, y: f64, speed: f64, size: usize) -> Self {
        Self { x, y, speed, size }
    }
}