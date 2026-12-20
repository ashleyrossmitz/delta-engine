pub(crate) struct Renderer {
    buffer: Vec<u32>,
    width: usize,
    height: usize,
    background_color: u32
}

impl Renderer {
    pub(crate) fn new(color: u32, width: usize, height: usize) -> Self {
        Self { buffer: vec![color; width * height], width, height, background_color: color }
    }

    pub(crate) fn clear(&mut self) {
        self.buffer.fill(self.background_color);
    }

    pub(crate) fn draw_square(&mut self, x: f64, y: f64, size: usize, color: u32) {
        for py in y as usize..y as usize + size {
            for px in x as usize..x as usize + size {
                self.buffer[py * self.width + px] = color;
            }
        }
    }

    pub(crate) fn buffer(&self) -> &[u32] {
        &self.buffer
    }

    pub(crate) fn rgb(r: u8, g: u8, b: u8) -> u32 {
        let (r, g, b) = (r as u32, g as u32, b as u32);
        (r << 16) | (g << 8) | b
    }
}

