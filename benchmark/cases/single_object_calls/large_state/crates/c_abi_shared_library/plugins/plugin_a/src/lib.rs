//! Plugin state and method implementation.
struct PluginA {
    words: Box<[u64; 64]>,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self {
            words: Box::new(std::array::from_fn(|i| seed.wrapping_add(i as u64 * 7919))),
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.words[input as usize & 63])
    }
}
unsafe extern "C" fn create(seed: u64) -> *mut () {
    Box::into_raw(Box::new(PluginA::new(seed))).cast()
}
unsafe extern "C" fn call(state: *const (), input: u64) -> u64 {
    unsafe { &*state.cast::<PluginA>() }.calculate(input)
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
