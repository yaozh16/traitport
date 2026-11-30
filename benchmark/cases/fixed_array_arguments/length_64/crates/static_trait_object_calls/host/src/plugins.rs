//! Plugin implementations for this static calling convention.
use std::hint::black_box;
struct PluginA {
    seed: u64,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, inputs: &[u64; 64]) -> u64 {
        inputs.iter().fold(0u64, |sum, &input| {
            sum.wrapping_add(input.wrapping_add(self.seed))
        })
    }
}
pub trait PluginTraitA {
    fn call(&self, inputs: &[u64; 64]) -> u64;
}
impl PluginTraitA for PluginA {
    fn call(&self, inputs: &[u64; 64]) -> u64 {
        self.calculate(inputs)
    }
}
pub fn create(seed: u64) -> Box<dyn PluginTraitA> {
    black_box(Box::new(PluginA::new(seed)))
}
