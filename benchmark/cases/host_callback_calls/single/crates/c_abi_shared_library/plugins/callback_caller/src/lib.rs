//! Plugin state and method implementation.
struct CallbackCaller {
    seed: u64,
    context: u64,
    callback: unsafe extern "C" fn(u64, u64) -> u64,
}
impl CallbackCaller {
    fn new(seed: u64, context: u64, callback: u64) -> Self {
        // The host keeps its context alive until this object is destroyed.
        Self {
            seed,
            context,
            callback: unsafe { std::mem::transmute(callback as usize) },
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        let local = input.wrapping_add(self.seed);
        unsafe { (self.callback)(self.context, local) }
            .rotate_left(3)
            .wrapping_add(self.seed)
    }
}
unsafe extern "C" fn create(seed: u64, context: u64, callback: u64) -> *mut () {
    Box::into_raw(Box::new(CallbackCaller::new(seed, context, callback))).cast()
}
unsafe extern "C" fn call(state: *const (), input: u64) -> u64 {
    unsafe { &*state.cast::<CallbackCaller>() }.calculate(input)
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<CallbackCaller>()) });
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    call,
    destroy,
};
