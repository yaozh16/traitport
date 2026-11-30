//! Plugin state and method implementation.
struct PluginA2 {
    seed: u64,
}
impl PluginA2 {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.rotate_left(11) ^ self.seed
    }
}
unsafe extern "C" fn create(seed: u64) -> *mut () {
    Box::into_raw(Box::new(PluginA2::new(seed))).cast()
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
