//! Plugin state and method implementation.
struct PluginA3 {
    seed: u64,
    next: api::Object,
}
impl PluginA3 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(directory)).join(
            "libplugin_chain_calls_four_plugins_scalar_input_c_abi_shared_library_plugin_a4.so",
        );
        let factory = api::load(&path);
        let next = api::Object {
            state: unsafe { (factory.create)(seed + 1, directory.as_ptr(), directory.len()) },
            factory: factory,
        };
        Self { seed, next }
    }
    fn calculate(&self, input: u64) -> u64 {
        let local = input.wrapping_mul(self.seed | 1).wrapping_add(31);
        self.next.call(local).rotate_left(3).wrapping_add(self.seed)
    }
}
unsafe extern "C" fn create(seed: u64, directory: *const u8, length: usize) -> *mut () {
    let directory = unsafe { std::slice::from_raw_parts(directory, length) };
    Box::into_raw(Box::new(PluginA3::new(seed, directory))).cast()
}
unsafe extern "C" fn call(state: *const (), input: u64) -> u64 {
    unsafe { &*state.cast::<PluginA3>() }.calculate(input)
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<PluginA3>()) });
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    call,
    destroy,
};
