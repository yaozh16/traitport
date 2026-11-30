//! Plugin implementations for this static calling convention.
use std::hint::black_box;
struct PluginA {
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
pub trait PluginTraitA {
    fn call(&self, input: u64) -> u64;
}
impl PluginTraitA for PluginA {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
pub fn create(seed: u64) -> Box<dyn PluginTraitA> {
    black_box(Box::new(PluginA::new(seed)))
}
