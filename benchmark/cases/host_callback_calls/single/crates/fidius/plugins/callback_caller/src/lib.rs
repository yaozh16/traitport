//! Call the host's bound Fidius interface and adjust the returned target result.
use api::{__fidius_PluginTraitA, PluginTraitA};

struct CallbackCaller {
    seed: u64,
    host: api::HostCallbackClient,
}

impl CallbackCaller {
    fn configure(seed: u64) -> Self {
        Self {
            seed,
            host: api::HostCallbackClient::bound().unwrap(),
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.host
            .invoke(&input.wrapping_add(self.seed))
            .unwrap()
            .rotate_left(3)
            .wrapping_add(self.seed)
    }
}

#[fidius::plugin_impl(PluginTraitA, config = u64)]
impl PluginTraitA for CallbackCaller {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
