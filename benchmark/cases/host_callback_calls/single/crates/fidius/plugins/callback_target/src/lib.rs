//! Plugin state and method implementation.
use api::{__fidius_PluginTraitA, PluginTraitA};

struct CallbackTarget {
    seed: u64,
}
impl CallbackTarget {
    fn configure(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.rotate_left(11) ^ self.seed
    }
}

#[fidius::plugin_impl(PluginTraitA, config = u64)]
impl PluginTraitA for CallbackTarget {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
