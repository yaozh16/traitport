//! Plugin state and method implementation.
use api::PluginTraitADyn;
#[path = "../../../../../stages/plugin_a2.rs"]
mod stage;
struct PluginA2 {
    stage: stage::State,
    next: api::Object,
}
impl PluginA2 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(directory))
            .join("libplugin_chain_calls_four_plugins_packed_input_stabby_plugin_a3.so");
        let factory = api::load(&path);
        let next = unsafe { factory(seed.wrapping_add(1), directory.as_ptr(), directory.len()) };
        Self {
            stage: stage::State::new(seed),
            next,
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.stage.call(input, |input| self.next.call(input))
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
