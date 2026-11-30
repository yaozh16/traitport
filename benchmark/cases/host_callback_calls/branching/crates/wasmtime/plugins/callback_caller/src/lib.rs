//! Invoke the callback imported from the host.
#[path = "../../../../../caller.rs"]
mod caller;
#[link(wasm_import_module = "host")]
extern "C" {
    fn callback(input: u64) -> u64;
}
pub struct Caller {
    seed: u64,
}
#[no_mangle]
pub extern "C" fn create(seed: u64) -> *mut Caller {
    Box::into_raw(Box::new(Caller { seed }))
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const Caller, input: u64) -> u64 {
    let state = unsafe { &*state };
    caller::call_callbacks(state.seed, input, |input| unsafe { callback(input) })
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut Caller) {
    drop(unsafe { Box::from_raw(state) });
}
