//! Hash length-prefixed keys and return a status tag with an in-place payload.
#[no_mangle]
pub extern "C" fn allocate(capacity: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; capacity].into_boxed_slice()).cast()
}

#[no_mangle]
pub unsafe extern "C" fn submit(input: *mut u8, len: usize, id: u64) -> u32 {
    let data = unsafe { std::slice::from_raw_parts_mut(input, len) };
    let mut keys = &data[..];
    let mut digest = id;
    while !keys.is_empty() {
        let n = u32::from_le_bytes(keys.split_off(..4).unwrap().try_into().unwrap());
        let key = keys.split_off(..n as usize).unwrap();
        digest = digest.rotate_left(7) ^ key[0] as u64;
    }
    if id % 8 == 0 {
        return 0;
    }
    data[..8].copy_from_slice(&digest.to_le_bytes());
    if id % 8 == 1 {
        1
    } else {
        2
    }
}
#[no_mangle]
pub unsafe extern "C" fn release(input: *mut u8, capacity: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(input, capacity)) });
}
