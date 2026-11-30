//! Plugin state and method implementation.
pub struct PluginA1 {
    seed: u64,
}
impl PluginA1 {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.seed)
    }
}

#[no_mangle]
pub extern "C" fn create(seed: u64) -> *mut PluginA1 {
    Box::into_raw(Box::new(PluginA1::new(seed)))
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const PluginA1, input: u64) -> u64 {
    unsafe { &*state }.calculate(input)
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut PluginA1) {
    drop(unsafe { Box::from_raw(state) });
}
