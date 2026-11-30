//! Plugin state and method implementation.
use api::{__fidius_PluginTraitA, PluginTraitA};

struct PluginA4 {
    seed: u64,
}
impl PluginA4 {
    fn configure(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        (input ^ self.seed).rotate_right(17).wrapping_add(97)
    }
}

#[fidius::plugin_impl(PluginTraitA, config = u64)]
impl PluginTraitA for PluginA4 {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
