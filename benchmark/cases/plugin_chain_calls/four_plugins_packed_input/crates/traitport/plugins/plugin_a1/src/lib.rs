//! Plugin state and method implementation.
#[path = "../../../../../stages/plugin_a1.rs"]
mod stage;
struct PluginA1 {
    stage: stage::State,
    next: api::Object,
}
impl PluginA1 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(directory))
            .join("libplugin_chain_calls_four_plugins_packed_input_traitport_plugin_a2.so");
        let factory = api::load(&path);
        let next = factory.create(seed.wrapping_add(1), directory);
        Self {
            stage: stage::State::new(seed),
            next,
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.stage.call(input, |input| self.next.call(input))
    }
}
impl api::PluginTraitA for PluginA1 {
    fn create(seed: u64, directory: &[u8]) -> Self {
        Self::new(seed, directory)
    }
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
traitport::export!(heap; api::PluginTraitAModule => PluginA1);
