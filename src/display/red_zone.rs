#[derive(Debug, Clone, Copy)]
pub struct RedZone {
    pub start: f64,
}

impl RedZone {
    pub const fn new(start: f64) -> Self {
        Self { start }
    }

    pub fn contains(&self, value: f64) -> bool {
        value >= self.start
    }
}
