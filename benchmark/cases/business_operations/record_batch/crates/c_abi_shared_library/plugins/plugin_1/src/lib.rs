//! Read every path in the selected prefix of prepared records.

/// # Safety
/// Records, path arrays and byte ranges must be readable until return.
#[no_mangle]
pub unsafe extern "C" fn inspect(records: *const api::Record, len: usize) -> u64 {
    let records = unsafe { std::slice::from_raw_parts(records, len) };
    let mut hash = 0u64;
    for record in records {
        hash ^= record.id;
        for path in unsafe { std::slice::from_raw_parts(record.paths, record.len) } {
            let bytes = unsafe { std::slice::from_raw_parts(path.data, path.len) };
            hash = bytes
                .iter()
                .fold(hash, |h, &byte| h.rotate_left(3) ^ u64::from(byte));
        }
    }
    hash
}
