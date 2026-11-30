//! Plugin implementations for this static calling convention.
use std::hint::black_box;
pub struct PluginA {
    words: Box<[u64; 64]>,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self {
            words: Box::new(std::array::from_fn(|i| seed.wrapping_add(i as u64 * 7919))),
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.words[input as usize & 63])
    }
}
impl PluginA {
    pub fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
pub type Object = PluginA;
pub fn create(seed: u64) -> Object {
    black_box(PluginA::new(seed))
}
