//! Plugin state and method implementation.
struct PluginA {
    seed: u64,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, inputs: &[u64]) -> u64 {
        inputs.iter().fold(0u64, |sum, &input| {
            sum.wrapping_add(input.wrapping_add(self.seed))
        })
    }
}
unsafe extern "C" fn create(seed: u64) -> *mut () {
    Box::into_raw(Box::new(PluginA::new(seed))).cast()
}
unsafe extern "C" fn call(state: *const (), inputs: *const u64, length: usize) -> u64 {
    unsafe { &*state.cast::<PluginA>() }
        .calculate(unsafe { std::slice::from_raw_parts(inputs, length) })
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<PluginA>()) });
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    call,
    destroy,
};
