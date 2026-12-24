//! Encode the ordered fields during each request and inspect the full wire data.

/// # Safety
/// The host must lend a readable buffer containing all `len` bytes for this call.
#[no_mangle]
pub unsafe extern "C" fn evaluate(data: *const u8, len: usize) -> u64 {
    let fields = unsafe { std::slice::from_raw_parts(data, len) };
    fields
        .iter()
        .fold(0u64, |hash, &byte| hash.rotate_left(5) ^ u64::from(byte))
}
