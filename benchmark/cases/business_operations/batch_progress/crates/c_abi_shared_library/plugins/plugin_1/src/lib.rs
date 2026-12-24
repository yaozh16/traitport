//! Advance progress only for successful completions.
#[no_mangle]
pub extern "C" fn complete(id: u64) -> bool {
    id % 8 != 3
}
