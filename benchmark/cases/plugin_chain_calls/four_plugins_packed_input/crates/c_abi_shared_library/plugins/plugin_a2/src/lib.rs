//! Plugin state and method implementation.
#[path = "../../../../../stages/plugin_a2.rs"]
mod stage;
struct PluginA2 {
    stage: stage::State,
    next: api::Object,
}
impl PluginA2 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(directory)).join(
            "libplugin_chain_calls_four_plugins_packed_input_c_abi_shared_library_plugin_a3.so",
        );
        let factory = api::load(&path);
        let next = api::Object {
            state: unsafe {
                (factory.create)(seed.wrapping_add(1), directory.as_ptr(), directory.len())
            },
            factory: factory,
        };
        Self {
            stage: stage::State::new(seed),
            next,
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.stage.call(input, |input| self.next.call(input))
    }
}
unsafe extern "C" fn create(seed: u64, directory: *const u8, length: usize) -> *mut () {
    let directory = unsafe { std::slice::from_raw_parts(directory, length) };
    Box::into_raw(Box::new(PluginA2::new(seed, directory))).cast()
}
unsafe extern "C" fn call(state: *const (), input: u64) -> u64 {
    unsafe { &*state.cast::<PluginA2>() }.calculate(input)
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<PluginA2>()) });
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    call,
    destroy,
};
