//! Plugin implementations for this static calling convention.
use std::hint::black_box;
pub trait PluginTraitA {
    fn call(&self, input: u64) -> u64;
}
struct PluginA1 {
    seed: u64,
}
impl PluginTraitA for PluginA1 {
    fn call(&self, input: u64) -> u64 {
        input.wrapping_add(self.seed)
    }
}
struct PluginA2 {
    seed: u64,
}
impl PluginTraitA for PluginA2 {
    fn call(&self, input: u64) -> u64 {
        input.rotate_left(11) ^ self.seed
    }
}
struct PluginA3 {
    seed: u64,
}
impl PluginTraitA for PluginA3 {
    fn call(&self, input: u64) -> u64 {
        input.wrapping_mul(self.seed | 1).wrapping_add(31)
    }
}
struct PluginA4 {
    seed: u64,
}
impl PluginTraitA for PluginA4 {
    fn call(&self, input: u64) -> u64 {
        (input ^ self.seed).rotate_right(17).wrapping_add(97)
    }
}
pub type Object = Box<dyn PluginTraitA>;
pub fn create_plugin_a1(seed: u64) -> Object {
    black_box(Box::new(PluginA1 { seed }))
}
pub fn create_plugin_a2(seed: u64) -> Object {
    black_box(Box::new(PluginA2 { seed }))
}
pub fn create_plugin_a3(seed: u64) -> Object {
    black_box(Box::new(PluginA3 { seed }))
}
pub fn create_plugin_a4(seed: u64) -> Object {
    black_box(Box::new(PluginA4 { seed }))
}
