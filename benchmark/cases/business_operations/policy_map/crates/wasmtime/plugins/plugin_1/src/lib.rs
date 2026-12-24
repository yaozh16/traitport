//! Consume every byte of the guest policy, including key and value lengths.
#[no_mangle]
pub extern "C" fn allocate(capacity: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; capacity].into_boxed_slice()).cast()
}

// The host provides a prefix of the allocated block.
#[no_mangle]
pub unsafe extern "C" fn evaluate(input: *const u8, len: usize) -> u64 {
    unsafe { std::slice::from_raw_parts(input, len) }
        .iter()
        .fold(0u64, |h, &b| h.rotate_left(5) ^ b as u64)
}

#[no_mangle]
pub unsafe extern "C" fn release(input: *mut u8, capacity: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(input, capacity)) });
}
