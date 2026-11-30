//! Plugin state and method implementation.
use api::Config;
use api::{__fidius_PluginTraitA, PluginTraitA};

#[path = "../../../../../stages/plugin_a3.rs"]
mod stage;
struct PluginA3 {
    stage: stage::State,
    next: api::PluginTraitAClient,
}
impl PluginA3 {
    fn configure(config: Config) -> Self {
        let seed = config.seed;
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(&config.directory))
            .join("libplugin_chain_calls_four_plugins_packed_input_fidius_plugin_a4.so");
        let factory = api::load(&path);
        let next = api::create(
            factory,
            &Config {
                seed: seed.wrapping_add(1),
                ..config
            },
        );
        Self {
            stage: stage::State::new(seed),
            next,
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.stage
            .call(input, |input| self.next.call(&input).unwrap())
    }
}

#[fidius::plugin_impl(PluginTraitA, config = Config)]
impl PluginTraitA for PluginA3 {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
