//! Create the stateless operation for selection 1.
#[no_mangle]
pub extern "C" fn create() -> extern "C" fn(u64) -> u64 {
    apply
}

extern "C" fn apply(value: u64) -> u64 {
    value.rotate_left(5) ^ 1
}
