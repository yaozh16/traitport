//! Inspect borrowed C record fields without transferring their ownership.
mod workload;
struct Inspector;
unsafe extern "C" fn create() -> *mut () {
    Box::into_raw(Box::new(Inspector)).cast()
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<Inspector>()) });
}
unsafe extern "C" fn inspect(
    _state: *const (),
    header: *const api::Header,
    payload: *const api::Payload,
) -> u64 {
    let header = unsafe { &*header };
    let payload = unsafe { &*payload };
    let tags = unsafe { payload.tags.as_slice() };
    workload::Digest::record(
        header.id,
        unsafe { header.title.as_slice() },
        tags.iter().map(|tag| unsafe { tag.as_slice() }),
        unsafe { payload.values.as_slice() },
    )
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    inspect,
    destroy,
};
