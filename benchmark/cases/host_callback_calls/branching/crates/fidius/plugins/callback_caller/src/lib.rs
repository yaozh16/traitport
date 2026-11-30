//! Invoke the host callback through the bound Fidius interface.
#[path = "../../../../../caller.rs"]
mod caller;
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
        caller::call_callbacks(self.seed, input, |input| self.host.invoke(&input).unwrap())
    }
}

#[fidius::plugin_impl(PluginTraitA, config = u64)]
impl PluginTraitA for CallbackCaller {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
