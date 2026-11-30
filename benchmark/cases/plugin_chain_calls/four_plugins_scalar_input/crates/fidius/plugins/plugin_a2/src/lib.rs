//! Plugin state and method implementation.
use api::Config;
use api::{__fidius_PluginTraitA, PluginTraitA};

struct PluginA2 {
    seed: u64,
    next: api::PluginTraitAClient,
}
impl PluginA2 {
    fn configure(config: Config) -> Self {
        let seed = config.seed;
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(&config.directory))
            .join("libplugin_chain_calls_four_plugins_scalar_input_fidius_plugin_a3.so");
        let factory = api::load(&path);
        let next = api::create(
            factory,
            &Config {
                seed: seed.wrapping_add(1),
                ..config
            },
        );
        Self { seed, next }
    }
    fn calculate(&self, input: u64) -> u64 {
        let local = input.rotate_left(11) ^ self.seed;
        self.next
            .call(&local)
            .unwrap()
            .rotate_left(3)
            .wrapping_add(self.seed)
    }
}

#[fidius::plugin_impl(PluginTraitA, config = Config)]
impl PluginTraitA for PluginA2 {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
