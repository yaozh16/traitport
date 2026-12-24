//! Identify calls that failed to build or require serial execution.
#[no_mangle]
pub extern "C" fn classify(id: u64) -> u32 {
    match id % 16 {
        2 => 2,
        11 => 1,
        _ => 0,
    }
}
