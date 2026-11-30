//! Check unique ownership and release order independently from the measured provider.
use complex_value_calls_owned_result_c_abi_shared_library_interface::{
    Factory, Object, RawReport, Slice,
};
use std::sync::atomic::{AtomicUsize, Ordering};

static RESULT_RELEASES: AtomicUsize = AtomicUsize::new(0);
static OBJECT_RELEASES: AtomicUsize = AtomicUsize::new(0);

struct Owned {
    text: String,
    values: Vec<u64>,
}
unsafe extern "C" fn create() -> *mut () {
    Box::into_raw(Box::new(0u64)).cast()
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<u64>()) });
    OBJECT_RELEASES.fetch_add(1, Ordering::SeqCst);
}
unsafe extern "C" fn release(owner: *mut ()) {
    drop(unsafe { Box::from_raw(owner.cast::<Owned>()) });
    RESULT_RELEASES.fetch_add(1, Ordering::SeqCst);
}
unsafe extern "C" fn build(_: *const (), request: u64) -> RawReport {
    let owner = Box::new(Owned {
        text: format!("request-{request}"),
        values: vec![request],
    });
    RawReport {
        id: request,
        title: Slice::from_slice(owner.text.as_bytes()),
        tags: Slice::from_slice(&[]),
        values: Slice::from_slice(&owner.values),
        owner: Box::into_raw(owner).cast(),
        release,
    }
}
static FACTORY: Factory = Factory {
    create,
    build,
    destroy,
};

#[test]
fn results_outlive_the_producer_and_release_once_in_drop_order() {
    // The test factory uses independently allocated field owners and static entry points.
    let object = unsafe { Object::new(&FACTORY) };
    let first = object.build(17);
    let second = object.build(43);
    assert_eq!(RESULT_RELEASES.load(Ordering::SeqCst), 0);
    drop(object);
    assert_eq!(OBJECT_RELEASES.load(Ordering::SeqCst), 1);
    assert_eq!(first.title(), "request-17");
    assert_eq!(second.values(), &[43]);
    drop(first);
    assert_eq!(RESULT_RELEASES.load(Ordering::SeqCst), 1);
    assert_eq!(second.title(), "request-43");
    assert_eq!(second.id(), 43);
    drop(second);
    assert_eq!(RESULT_RELEASES.load(Ordering::SeqCst), 2);
}
