//! Plugin state and method implementation.
struct PluginA3 {
    seed: u64,
}
impl PluginA3 {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_mul(self.seed | 1).wrapping_add(31)
    }
}
unsafe extern "C" fn create(seed: u64) -> *mut () {
    Box::into_raw(Box::new(PluginA3::new(seed))).cast()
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
