type Callback = unsafe extern "C" fn(*mut (), *const u8, usize) -> bool;
/// # Safety
/// The supplied context must accept synchronous, non-retained callback invocations.
#[no_mangle]
pub unsafe extern "C" fn run_rows(seed: u64, context: *mut (), call: Callback) -> u64 {
    let visit = |bytes: &[u8]| unsafe { call(context, bytes.as_ptr(), bytes.len()) };

    // Treat both stream lengths as runtime input so the compiler cannot
    // unroll the entire retry into thirteen layout-sensitive call sites.
    let [first, retry] = std::hint::black_box([4u64, 8]);
    for j in 0..first {
        if !visit(&(seed + j).to_le_bytes()) {
            return 0;
        }
    }
    if !visit(&[]) {
        return 0;
    }
    for j in 0..retry {
        if !visit(&(seed + j + 17).to_le_bytes()) {
            return 0;
        }
    }
    seed + 24
}
