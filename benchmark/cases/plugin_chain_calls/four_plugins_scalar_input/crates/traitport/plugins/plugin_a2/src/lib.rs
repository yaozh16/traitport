//! Plugin state and method implementation.
struct PluginA2 {
    seed: u64,
    next: api::Object,
}
impl PluginA2 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(directory))
            .join("libplugin_chain_calls_four_plugins_scalar_input_traitport_plugin_a3.so");
        let factory = api::load(&path);
        let next = factory.create(seed + 1, directory);
        Self { seed, next }
    }
    fn calculate(&self, input: u64) -> u64 {
        let local = input.rotate_left(11) ^ self.seed;
        self.next.call(local).rotate_left(3).wrapping_add(self.seed)
    }
}
impl api::PluginTraitA for PluginA2 {
    fn create(seed: u64, directory: &[u8]) -> Self {
        Self::new(seed, directory)
    }
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
traitport::export!(heap; api::PluginTraitAModule => PluginA2);
