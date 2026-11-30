//! Look up a value in an eight-entry table.
pub struct State([u64; 8]);

impl State {
    pub fn new(seed: u64) -> Self {
        Self([3, 4, 5, 6, 8, 10, 13, 16].map(|value| value + (seed & 3)))
    }

    #[inline]
    pub fn call(&self, index: u64) -> u64 {
        self.0[(index & 7) as usize]
    }
}
