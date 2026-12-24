//! Read each ordered list of indices from the same input batch.

/// # Safety
/// Both arrays must remain readable at their declared lengths for this call.
/// Each index is in bounds for the data array.
#[no_mangle]
pub unsafe extern "C" fn consume(
    values: *const u64,
    len: usize,
    indices: *const u32,
    count: usize,
) -> u64 {
    let data = unsafe { std::slice::from_raw_parts(values, len) };
    let route = unsafe { std::slice::from_raw_parts(indices, count) };
    route.iter().fold(0u64, |hash, &index| {
        hash.rotate_left(3) ^ data[index as usize]
    })
}
