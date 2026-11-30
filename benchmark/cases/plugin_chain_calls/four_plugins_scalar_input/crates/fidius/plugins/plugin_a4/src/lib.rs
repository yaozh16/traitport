//! Plugin state and method implementation.
use api::Config;
use api::{__fidius_PluginTraitA, PluginTraitA};

struct PluginA4 {
    seed: u64,
}
impl PluginA4 {
    fn configure(config: Config) -> Self {
        let seed = config.seed;
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        let local = (input ^ self.seed).rotate_right(17).wrapping_add(97);
        local
    }
}

#[fidius::plugin_impl(PluginTraitA, config = Config)]
impl PluginTraitA for PluginA4 {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
