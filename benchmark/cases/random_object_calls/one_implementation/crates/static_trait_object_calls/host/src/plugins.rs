//! Plugin implementations for this static calling convention.
use std::hint::black_box;
struct PluginA {
    seed: u64,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.seed)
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
