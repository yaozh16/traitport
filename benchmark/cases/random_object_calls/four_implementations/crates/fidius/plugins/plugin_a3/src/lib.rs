//! Plugin state and method implementation.
use api::{__fidius_PluginTraitA, PluginTraitA};

struct PluginA3 {
    seed: u64,
}
impl PluginA3 {
    fn configure(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_mul(self.seed | 1).wrapping_add(31)
    }
}

#[fidius::plugin_impl(PluginTraitA, config = u64)]
impl PluginTraitA for PluginA3 {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
