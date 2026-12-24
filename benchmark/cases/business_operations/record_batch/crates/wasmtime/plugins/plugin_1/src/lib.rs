//! Walk the guest record prefix without allocating a second copy of its paths.
#[no_mangle]
pub extern "C" fn allocate(capacity: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; capacity].into_boxed_slice()).cast()
}

#[no_mangle]
pub unsafe extern "C" fn inspect(input: *const u8, len: usize) -> u64 {
    // Each id is followed by a path count, then length-prefixed bytes.
    let mut records = unsafe { std::slice::from_raw_parts(input, len) };
    let mut hash = 0;
    while !records.is_empty() {
        hash ^= u64::from_le_bytes(records.split_off(..8).unwrap().try_into().unwrap());
        let count = u32::from_le_bytes(records.split_off(..4).unwrap().try_into().unwrap());
        for _ in 0..count {
            let n = u32::from_le_bytes(records.split_off(..4).unwrap().try_into().unwrap());
            let path = records.split_off(..n as usize).unwrap();
            for &byte in path {
                hash = hash.rotate_left(3) ^ byte as u64;
            }
        }
    }
    hash
}
#[no_mangle]
pub unsafe extern "C" fn release(input: *mut u8, capacity: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(input, capacity)) });
}
