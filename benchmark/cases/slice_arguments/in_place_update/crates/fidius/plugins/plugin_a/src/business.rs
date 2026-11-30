//! Provider state and wrapping addition for this implementation.
pub struct Calibration {
    offset: u64,
}
impl Calibration {
    pub fn new(offset: u64) -> Self {
        Self { offset }
    }
    pub fn update(&self, values: &mut [u64]) {
        for value in values {
            *value = value.wrapping_add(self.offset);
        }
    }
}
