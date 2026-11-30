//! Plugin implementations for this static calling convention.
use std::hint::black_box;
struct PluginA1 {
    seed: u64,
}
impl PluginA1 {
    fn call(&self, input: u64) -> u64 {
        input.wrapping_add(self.seed)
    }
}
struct PluginA2 {
    seed: u64,
}
impl PluginA2 {
    fn call(&self, input: u64) -> u64 {
        input.rotate_left(11) ^ self.seed
    }
}
struct PluginA3 {
    seed: u64,
}
impl PluginA3 {
    fn call(&self, input: u64) -> u64 {
        input.wrapping_mul(self.seed | 1).wrapping_add(31)
    }
}
struct PluginA4 {
    seed: u64,
}
impl PluginA4 {
    fn call(&self, input: u64) -> u64 {
        (input ^ self.seed).rotate_right(17).wrapping_add(97)
    }
}
pub struct Object {
    seed: u64,
    call: fn(u64, u64) -> u64,
}
impl Object {
    pub fn call(&self, input: u64) -> u64 {
        (self.call)(self.seed, input)
    }
}
pub fn create_plugin_a1(seed: u64) -> Object {
    Object {
        seed,
        call: black_box(|seed, input| PluginA1 { seed }.call(input)),
    }
}
pub fn create_plugin_a2(seed: u64) -> Object {
    Object {
        seed,
        call: black_box(|seed, input| PluginA2 { seed }.call(input)),
    }
}
pub fn create_plugin_a3(seed: u64) -> Object {
    Object {
        seed,
        call: black_box(|seed, input| PluginA3 { seed }.call(input)),
    }
}
pub fn create_plugin_a4(seed: u64) -> Object {
    Object {
        seed,
        call: black_box(|seed, input| PluginA4 { seed }.call(input)),
    }
}
