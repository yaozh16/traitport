//! Plugin state and method implementation.
#[path = "../../../../../stages/plugin_a4.rs"]
mod stage;
struct PluginA4 {
    stage: stage::State,
}
impl PluginA4 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        let _ = directory;
        Self {
            stage: stage::State::new(seed),
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.stage.call(input)
    }
}
unsafe extern "C" fn create(seed: u64, directory: *const u8, length: usize) -> *mut () {
    let directory = unsafe { std::slice::from_raw_parts(directory, length) };
    Box::into_raw(Box::new(PluginA4::new(seed, directory))).cast()
}
unsafe extern "C" fn call(state: *const (), input: u64) -> u64 {
    unsafe { &*state.cast::<PluginA4>() }.calculate(input)
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<PluginA4>()) });
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    call,
    destroy,
};
