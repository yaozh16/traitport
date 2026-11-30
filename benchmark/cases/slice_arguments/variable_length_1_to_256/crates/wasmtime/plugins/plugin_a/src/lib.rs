//! Plugin-owned state exported through Core Wasm scalar functions.
pub struct PluginA {
    seed: u64,
}
#[no_mangle]
pub extern "C" fn create(seed: u64) -> *mut PluginA {
    Box::into_raw(Box::new(PluginA { seed }))
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut PluginA) {
    drop(unsafe { Box::from_raw(state) });
}
// One aligned buffer is reused for every host-to-plugin transfer.
#[no_mangle]
pub extern "C" fn allocate_input() -> *mut [u64; 256] {
    Box::into_raw(Box::new([0; 256]))
}
#[no_mangle]
pub unsafe extern "C" fn free_input(input: *mut [u64; 256]) {
    drop(unsafe { Box::from_raw(input) });
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const PluginA, input: *const u64, length: usize) -> u64 {
    let seed = unsafe { &*state }.seed;
    unsafe { std::slice::from_raw_parts(input, length) }
        .iter()
        .fold(0u64, |sum, &value| {
            sum.wrapping_add(value.wrapping_add(seed))
        })
}
