//! Plugin state and method implementation.
use api::FixedInput;
use api::{__fidius_PluginTraitA, PluginTraitA};

struct PluginA {
    seed: u64,
}
impl PluginA {
    fn configure(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, inputs: &[u64; 64]) -> u64 {
        inputs.iter().fold(0u64, |sum, &input| {
            sum.wrapping_add(input.wrapping_add(self.seed))
        })
    }
}

#[fidius::plugin_impl(PluginTraitA, config = u64)]
impl PluginTraitA for PluginA {
    fn call(&self, input: FixedInput) -> u64 {
        self.calculate(&input.0)
    }
}

fidius::fidius_plugin_registry!();
