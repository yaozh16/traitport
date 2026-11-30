//! Call back into the host with the target object's handle.
#[link(wasm_import_module = "host")]
extern "C" {
    fn callback(target: u32, input: u64) -> u64;
}
pub struct Caller {
    seed: u64,
    target: u32,
}
#[no_mangle]
pub extern "C" fn create(seed: u64, target: u32) -> *mut Caller {
    Box::into_raw(Box::new(Caller { seed, target }))
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const Caller, input: u64) -> u64 {
    let state = unsafe { &*state };
    unsafe { callback(state.target, input.wrapping_add(state.seed)) }
        .rotate_left(3)
        .wrapping_add(state.seed)
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut Caller) {
    drop(unsafe { Box::from_raw(state) });
}
