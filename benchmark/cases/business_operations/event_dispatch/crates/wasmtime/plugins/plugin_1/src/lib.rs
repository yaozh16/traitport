//! Handle events after the host verifies their fields.
#[no_mangle]
pub extern "C" fn handle(id: u64, fields: u64) -> u64 {
    id.rotate_left(7) ^ fields
}
