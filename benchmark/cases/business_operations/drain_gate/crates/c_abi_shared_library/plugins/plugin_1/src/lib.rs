//! Consult pending work only when the active count reaches zero.
use std::ffi::c_void;

#[derive(Default)]
struct Service {
    index: std::cell::Cell<usize>,
}

extern "C" fn create() -> *mut c_void {
    Box::into_raw(Box::new(Service::default())).cast()
}

unsafe extern "C" fn destroy(handle: *mut c_void) {
    // Only this image recovers the allocation created by its factory.
    unsafe { drop(Box::from_raw(handle.cast::<Service>())) };
}

// Each entry borrows the handle until it returns. Calls are serialized by the host.
unsafe extern "C" fn active(handle: *mut c_void) -> usize {
    let service = unsafe { &*handle.cast::<Service>() };

    service.index.set(service.index.get().wrapping_add(1));
    (service.index.get() >> 1) & 1
}

unsafe extern "C" fn pending(handle: *mut c_void) -> bool {
    let service = unsafe { &*handle.cast::<Service>() };

    service.index.get() & 1 != 0
}

#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    destroy,
    active,
    pending,
};
