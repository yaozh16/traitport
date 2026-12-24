//! Process each message on the worker that owns the guest instance.
#[no_mangle]
pub extern "C" fn respond(id: u64) -> u64 {
    id.rotate_left(7)
}
