//! Plugin state and method implementation.
pub struct PluginA {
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

#[no_mangle]
pub extern "C" fn create(seed: u64) -> *mut PluginA {
    Box::into_raw(Box::new(PluginA::new(seed)))
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const PluginA, input: u64) -> u64 {
    unsafe { &*state }.calculate(input)
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut PluginA) {
    drop(unsafe { Box::from_raw(state) });
}
