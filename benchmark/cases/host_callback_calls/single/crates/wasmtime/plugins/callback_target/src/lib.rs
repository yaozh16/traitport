//! Plugin state and method implementation.
pub struct CallbackTarget {
    seed: u64,
}
impl CallbackTarget {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.rotate_left(11) ^ self.seed
    }
}

#[no_mangle]
pub extern "C" fn create(seed: u64) -> *mut CallbackTarget {
    Box::into_raw(Box::new(CallbackTarget::new(seed)))
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const CallbackTarget, input: u64) -> u64 {
    unsafe { &*state }.calculate(input)
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut CallbackTarget) {
    drop(unsafe { Box::from_raw(state) });
}
