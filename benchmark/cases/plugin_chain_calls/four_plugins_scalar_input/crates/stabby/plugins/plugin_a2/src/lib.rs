//! Plugin state and method implementation.
use api::PluginTraitADyn;
struct PluginA2 {
    seed: u64,
    next: api::Object,
}
impl PluginA2 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(directory))
            .join("libplugin_chain_calls_four_plugins_scalar_input_stabby_plugin_a3.so");
        let factory = api::load(&path);
        let next = unsafe { factory(seed + 1, directory.as_ptr(), directory.len()) };
        Self { seed, next }
    }
    fn calculate(&self, input: u64) -> u64 {
        let local = input.rotate_left(11) ^ self.seed;
        self.next.call(local).rotate_left(3).wrapping_add(self.seed)
    }
}
impl api::PluginTraitA for PluginA2 {
    extern "C" fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
#[stabby::export]
pub unsafe extern "C" fn create(seed: u64, directory: *const u8, length: usize) -> api::Object {
    let directory = unsafe { std::slice::from_raw_parts(directory, length) };
    stabby::boxed::Box::new(PluginA2::new(seed, directory)).into()
}
