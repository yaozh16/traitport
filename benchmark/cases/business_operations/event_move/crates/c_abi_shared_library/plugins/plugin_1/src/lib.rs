//! Transfer ownership of the payload even when the operation rejects it.

/// # Safety
/// The event owns a valid payload and a release function accepting it exactly once.
#[no_mangle]
pub unsafe extern "C" fn append(event: api::Event) -> api::Receipt {
    let accepted = event.id % 8 != 0;
    let value = if accepted {
        let bytes = unsafe { std::slice::from_raw_parts(event.data, event.len) };
        bytes
            .iter()
            .fold(event.id, |n, &byte| n.wrapping_add(u64::from(byte)))
    } else {
        event.id
    };
    // The host allocator also reclaims rejected payloads.
    unsafe { (event.release)(event.data, event.len) };
    api::Receipt { accepted, value }
}
