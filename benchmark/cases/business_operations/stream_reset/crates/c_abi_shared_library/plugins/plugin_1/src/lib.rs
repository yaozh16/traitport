type Callback = unsafe extern "C" fn(*mut (), *const u8, usize) -> bool;
/// # Safety
/// The supplied context must accept synchronous, non-retained callback invocations.
#[no_mangle]
pub unsafe extern "C" fn run_rows(seed: u64, context: *mut (), call: Callback) -> u64 {
    let visit = |bytes: &[u8]| unsafe { call(context, bytes.as_ptr(), bytes.len()) };

    for j in 0..4 {
        if !visit(&(seed + j).to_le_bytes()) {
            return 0;
        }
    }
    if !visit(&[]) {
        return 0;
    }
    for j in 0..8 {
        if !visit(&(seed + j + 17).to_le_bytes()) {
            return 0;
        }
    }
    seed + 24
}
