//! Generate a dense matrix from length-prefixed documents and transfer the result.
#[no_mangle]
pub extern "C" fn allocate(capacity: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; capacity].into_boxed_slice()).cast()
}

#[no_mangle]
pub unsafe extern "C" fn embed(input: *const u8, len: usize, width: usize) -> u64 {
    let mut docs = unsafe { std::slice::from_raw_parts(input, len) };
    let mut matrix = Vec::new();
    while !docs.is_empty() {
        let n = u32::from_le_bytes(docs.split_off(..4).unwrap().try_into().unwrap());
        let text = docs.split_off(..n as usize).unwrap();
        let seed = text.iter().fold(0u32, |sum, &b| sum.wrapping_add(b as u32));
        matrix.extend((0..width).map(|j| (seed + j as u32) as f32));
    }
    // Pair the offset with the element count so the host can validate row count.
    let cells = matrix.len();
    let ptr = Box::into_raw(matrix.into_boxed_slice()) as *mut f32 as u32;
    ((cells as u64) << 32) | u64::from(ptr)
}

#[no_mangle]
pub unsafe extern "C" fn release_matrix(ptr: *mut f32, cells: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, cells)) });
}

#[no_mangle]
pub unsafe extern "C" fn release_input(input: *mut u8, capacity: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(input, capacity)) });
}
