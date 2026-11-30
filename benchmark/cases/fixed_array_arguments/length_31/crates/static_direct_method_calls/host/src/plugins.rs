//! Plugin implementations for this static calling convention.
use std::hint::black_box;
pub struct PluginA {
    seed: u64,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, inputs: &[u64; 31]) -> u64 {
        inputs.iter().fold(0u64, |sum, &input| {
            sum.wrapping_add(input.wrapping_add(self.seed))
        })
    }
}
impl PluginA {
    pub fn call(&self, inputs: &[u64; 31]) -> u64 {
        self.calculate(inputs)
    }
}
pub type Object = PluginA;
pub fn create(seed: u64) -> Object {
    black_box(PluginA::new(seed))
}
