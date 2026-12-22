pub(crate) struct Collider {
    pub(crate) left: f64,
    pub(crate) right: f64,
    pub(crate) top: f64,
    pub(crate) bottom: f64
}

impl Collider {
    pub(crate) fn new(x: f64, y: f64, size: f64) -> Self {
        Self { left: x, right: x + size, top: y, bottom: y + size }
    }

    pub(crate) fn intersects(&self, second_object: &Collider) -> bool {
        if self.right > second_object.left
            && self.left < second_object.right
            && self.bottom > second_object.top
            && self.top < second_object.bottom {
                true
            } else {
                false
            }
    }
}