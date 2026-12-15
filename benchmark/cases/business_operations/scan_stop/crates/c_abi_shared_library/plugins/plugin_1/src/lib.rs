type Callback = unsafe extern "C" fn(*mut (), *const u8, usize) -> bool;
/// # Safety
/// The supplied context must accept synchronous, non-retained callback invocations.
#[no_mangle]
pub unsafe extern "C" fn run_rows(seed: u64, context: *mut (), call: Callback) -> usize {
    let visit = |bytes: &[u8]| unsafe { call(context, bytes.as_ptr(), bytes.len()) };

    if !visit(&[]) {
        return 0;
    }
    for j in 0..64 {
        let row = seed.wrapping_add(j).to_le_bytes();
        if !visit(&row) {
            return j as usize + 1;
        }
    }
    64
}
