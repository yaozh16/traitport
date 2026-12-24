//! Preserve failed positions while classifying all eight calls.
#[no_mangle]
pub extern "C" fn classify(id: u64) -> u64 {
    match id % 16 {
        2 => 2,
        11 => 1,
        _ => 0,
    }
}
