//! Plugin state and method implementation.
use api::{__fidius_PluginTraitA, PluginTraitA};

struct PluginA {
    seed: u64,
}
impl PluginA {
    fn configure(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.seed)
    }
}

#[fidius::plugin_impl(PluginTraitA, config = u64)]
impl PluginTraitA for PluginA {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
