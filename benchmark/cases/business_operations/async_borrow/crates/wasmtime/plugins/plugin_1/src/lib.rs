//! Split the guest operation at its suspension point.
#[link(wasm_import_module = "host")]
extern "C" {
    fn wake();
}

#[no_mangle]
pub extern "C" fn suspend() {
    unsafe { wake() };
}

// Only the resumed poll transports the eight borrowed bytes and the context.
#[no_mangle]
pub extern "C" fn resume(request: u64, context: u64) -> u64 {
    request
        .to_le_bytes()
        .iter()
        .fold(context, |h, &b| h.rotate_left(7) ^ u64::from(b))
}
