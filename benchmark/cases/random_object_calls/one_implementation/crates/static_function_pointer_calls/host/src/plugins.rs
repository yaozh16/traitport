//! Plugin implementations for this static calling convention.
use std::hint::black_box;
pub struct PluginA {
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
impl PluginA {
    pub fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
pub type Object = PluginA;
pub fn create(seed: u64) -> Object {
    black_box(PluginA::new(seed))
}
