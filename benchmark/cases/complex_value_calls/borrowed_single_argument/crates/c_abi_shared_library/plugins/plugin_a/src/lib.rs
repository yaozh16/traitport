//! Inspect borrowed C record fields without transferring their ownership.
mod workload;
struct Inspector;
unsafe extern "C" fn create() -> *mut () {
    Box::into_raw(Box::new(Inspector)).cast()
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<Inspector>()) });
}
unsafe extern "C" fn inspect(_state: *const (), record: *const api::Record) -> u64 {
    let record = unsafe { &*record };
    let tags = unsafe { record.payload.tags.as_slice() };
    workload::Digest::record(
        record.header.id,
        unsafe { record.header.title.as_slice() },
        tags.iter().map(|tag| unsafe { tag.as_slice() }),
        unsafe { record.payload.values.as_slice() },
    )
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    inspect,
    destroy,
};
