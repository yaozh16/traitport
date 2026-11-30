//! Plugin state and method implementation.
struct CallbackTarget {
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
unsafe extern "C" fn create(seed: u64, _context: u64, _callback: u64) -> *mut () {
    Box::into_raw(Box::new(CallbackTarget::new(seed))).cast()
}
unsafe extern "C" fn call(state: *const (), input: u64) -> u64 {
    unsafe { &*state.cast::<CallbackTarget>() }.calculate(input)
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<CallbackTarget>()) });
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    call,
    destroy,
};
