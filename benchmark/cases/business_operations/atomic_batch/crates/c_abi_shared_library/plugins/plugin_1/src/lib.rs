//! Preserve the successful prefix unless the caller requested an atomic write.
use std::ffi::c_void;

#[derive(Default)]
struct Service {
    value: std::cell::Cell<u64>,
}

extern "C" fn create() -> *mut c_void {
    Box::into_raw(Box::new(Service::default())).cast()
}

unsafe extern "C" fn destroy(handle: *mut c_void) {
    // Only this image recovers the allocation created by its factory.
    unsafe { drop(Box::from_raw(handle.cast::<Service>())) };
}

// Each entry borrows the handle until it returns. Calls are serialized by the host.
unsafe extern "C" fn write(
    handle: *mut c_void,
    values: *const u64,
    count: usize,
    atomic: bool,
) -> u64 {
    let service = unsafe { &*handle.cast::<Service>() };
    // The input is borrowed from the caller for this write.
    let values = unsafe { std::slice::from_raw_parts(values, count) };

    let mut state = service.value.get();
    for &item in values {
        if item == 0 {
            return service.value.get();
        }
        state = state.rotate_left(3) ^ item;
        if !atomic {
            service.value.set(state);
        }
    }
    service.value.set(state);
    state
}

#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    destroy,
    write,
};
