//! Build independently allocated results and destroy them in this image.
mod business;
mod constants;
mod report;
use api::Slice;
use report::Report;
struct Owned {
    report: Report,
    tags: [Slice<u8>; constants::TAG_COUNTS[3]],
}
unsafe extern "C" fn create() -> *mut () {
    Box::into_raw(Box::new(0u64)).cast()
}
unsafe extern "C" fn destroy(state: *mut ()) {
    unsafe { drop(Box::from_raw(state.cast::<u64>())) };
}
unsafe extern "C" fn release(owner: *mut ()) {
    unsafe { drop(Box::from_raw(owner.cast::<Owned>())) };
}
unsafe extern "C" fn build(_: *const (), request: u64) -> api::RawReport {
    let report = business::build(request);
    let mut tags = [Slice::from_slice(&[]); constants::TAG_COUNTS[3]];
    for (slot, tag) in tags.iter_mut().zip(&report.tags) {
        *slot = Slice::from_slice(tag.as_bytes());
    }
    let owned = Box::new(Owned { report, tags });
    // Build field pointers after placing the owner's inline tag descriptors.
    let result = api::RawReport {
        id: owned.report.id,
        title: Slice::from_slice(owned.report.title.as_bytes()),
        tags: Slice::from_slice(&owned.tags[..owned.report.tags.len()]),
        values: Slice::from_slice(&owned.report.values),
        owner: Box::into_raw(owned).cast(),
        release,
    };
    result
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    build,
    destroy,
};
