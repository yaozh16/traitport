//! Fixed-array contract declared independently by the plugin.
#[traitport::interface(id = "test.arrays", version = 1)]
pub trait Arrays {
    fn create(seed: &[u64; 3]) -> Self;
    fn tick(&mut self, empty: &[u8; 0]) -> u64;
    fn sum(&self, values: &[u64; 17]) -> u64;
    fn wide(&self, values: &[u16; 257]) -> u64;
}

pub struct State(u64);
impl Arrays for State {
    fn create(seed: &[u64; 3]) -> Self {
        Self(seed.iter().copied().fold(0, u64::wrapping_add))
    }
    fn tick(&mut self, _empty: &[u8; 0]) -> u64 {
        self.0 = self.0.wrapping_add(1);
        self.0
    }
    fn sum(&self, values: &[u64; 17]) -> u64 {
        values.iter().copied().fold(self.0, u64::wrapping_add)
    }
    fn wide(&self, values: &[u16; 257]) -> u64 {
        values
            .iter()
            .fold(self.0, |total, &v| total.wrapping_add(v.into()))
    }
}
