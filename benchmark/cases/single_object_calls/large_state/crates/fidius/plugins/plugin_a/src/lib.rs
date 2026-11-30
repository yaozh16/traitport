//! Plugin state and method implementation.
use api::{__fidius_PluginTraitA, PluginTraitA};

struct PluginA {
    words: Box<[u64; 64]>,
}
impl PluginA {
    fn configure(seed: u64) -> Self {
        Self {
            words: Box::new(std::array::from_fn(|i| seed.wrapping_add(i as u64 * 7919))),
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.words[input as usize & 63])
    }
}

#[fidius::plugin_impl(PluginTraitA, config = u64)]
impl PluginTraitA for PluginA {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
