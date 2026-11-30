//! Read a complete record from the Core Wasm memory transport.
mod wire;
mod workload;
struct Inspector;
#[no_mangle]
pub extern "C" fn create() -> *mut () {
    Box::into_raw(Box::new(Inspector)).cast()
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<Inspector>()) });
}
#[no_mangle]
pub extern "C" fn allocate_input() -> *mut [u8; wire::CAPACITY] {
    Box::into_raw(Box::new([0; wire::CAPACITY]))
}
#[no_mangle]
pub unsafe extern "C" fn free_input(input: *mut [u8; wire::CAPACITY]) {
    drop(unsafe { Box::from_raw(input) });
}
#[no_mangle]
pub unsafe extern "C" fn inspect(_state: *const (), input: *const u8, length: usize) -> u64 {
    wire::inspect(unsafe { std::slice::from_raw_parts(input, length) })
}
