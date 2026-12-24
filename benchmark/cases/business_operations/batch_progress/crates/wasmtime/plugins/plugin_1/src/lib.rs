//! Fail every eighth completion at the specified offset.
#[no_mangle]
pub extern "C" fn complete(id: u64) -> u32 {
    u32::from(id % 8 != 3)
}
