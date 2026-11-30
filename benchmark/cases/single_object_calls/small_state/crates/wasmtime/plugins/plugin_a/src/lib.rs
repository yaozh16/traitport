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
#[no_mangle]
pub unsafe extern "C" fn call(state: *const PluginA, input: u64) -> u64 {
    input.wrapping_add(unsafe { &*state }.seed)
}
