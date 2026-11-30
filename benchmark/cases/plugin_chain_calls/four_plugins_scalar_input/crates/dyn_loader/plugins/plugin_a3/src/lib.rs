//! Plugin state and method implementation.
struct PluginA3 {
    seed: u64,
    next: api::Object,
}
impl PluginA3 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(directory))
            .join("libplugin_chain_calls_four_plugins_scalar_input_dyn_loader_plugin_a4.so");
        let factory = unsafe { api::load(&path) };
        let next = factory(seed + 1, directory);
        Self { seed, next }
    }
    fn calculate(&self, input: u64) -> u64 {
        let local = input.wrapping_mul(self.seed | 1).wrapping_add(31);
        self.next.call(local).rotate_left(3).wrapping_add(self.seed)
    }
}
impl api::PluginTraitA for PluginA3 {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|seed, directory| {
        api::Object::new(PluginA3::new(seed, directory))
    }))
}
