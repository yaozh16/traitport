//! Plugin state and method implementation.
pub struct PluginA3 {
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

#[no_mangle]
pub extern "C" fn create(seed: u64) -> *mut PluginA3 {
    Box::into_raw(Box::new(PluginA3::new(seed)))
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const PluginA3, input: u64) -> u64 {
    unsafe { &*state }.calculate(input)
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut PluginA3) {
    drop(unsafe { Box::from_raw(state) });
}
