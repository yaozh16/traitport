//! Distinguish an absent acknowledgement from acceptance and rejection.

use api::{Ack, Status};
/// # Safety
/// The caller lends a readable array of nonempty key strings for this call.
#[no_mangle]
pub unsafe extern "C" fn submit(keys: *const api::Text, len: usize, id: u64) -> Ack {
    let keys = unsafe { std::slice::from_raw_parts(keys, len) };
    let digest = keys.iter().fold(id, |state, s| {
        let bytes = unsafe { std::slice::from_raw_parts(s.data, s.len) };
        state.rotate_left(7) ^ u64::from(bytes[0])
    });
    match id % 8 {
        0 => Ack {
            status: Status::Missing,
            digest: 0,
        },
        1 => Ack {
            status: Status::Rejected,
            digest,
        },
        _ => Ack {
            status: Status::Accepted,
            digest,
        },
    }
}
