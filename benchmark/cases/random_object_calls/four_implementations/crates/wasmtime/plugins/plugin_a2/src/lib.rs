//! Plugin state and method implementation.
pub struct PluginA2 {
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

#[no_mangle]
pub extern "C" fn create(seed: u64) -> *mut PluginA2 {
    Box::into_raw(Box::new(PluginA2::new(seed)))
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const PluginA2, input: u64) -> u64 {
    unsafe { &*state }.calculate(input)
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut PluginA2) {
    drop(unsafe { Box::from_raw(state) });
}
