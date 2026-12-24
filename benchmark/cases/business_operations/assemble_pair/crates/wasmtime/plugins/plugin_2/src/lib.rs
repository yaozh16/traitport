//! Apply this module's transform to the previous module's output.
#[no_mangle]
pub extern "C" fn apply(value: u64) -> u64 {
    value.rotate_left(5) ^ 2
}
