pub(crate) struct Player {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) speed: f64,
    pub(crate) size: usize,
    pub(crate) coin_count: u64
}

impl Player {
    pub(crate) fn new(x: f64, y: f64, speed: f64, size: usize) -> Self {
        Self { x, y, speed, size, coin_count: 0 }
    }
}

// ==================================

pub(crate) struct Coin {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) size: usize
}

impl Coin {
    pub(crate) fn new(x: f64, y: f64, size: usize) -> Self {
        Self { x, y, size }
    }
}

pub(crate) struct CoinManager {
    pub(crate) coins: Vec<Coin>
}

impl CoinManager {
    pub(crate) fn new() -> Self {
        Self { coins: Vec::new() }
    }

    pub(crate) fn add_coin(&mut self, coin: Coin) {
        self.coins.push(coin);
    }
}