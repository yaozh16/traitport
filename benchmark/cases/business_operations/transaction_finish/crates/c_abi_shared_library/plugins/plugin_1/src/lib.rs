//! Keep one staged transaction and consume its token only on a matching finish.
use std::ffi::c_void;

#[derive(Default)]
struct Service {
    open: std::cell::Cell<Option<(u64, u64)>>,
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
unsafe extern "C" fn begin(handle: *mut c_void, id: u64) -> bool {
    let service = unsafe { &*handle.cast::<Service>() };

    if service.open.get().is_some() {
        return false;
    }
    service.open.set(Some((id, service.value.get())));
    true
}

unsafe extern "C" fn stage(handle: *mut c_void, x: u64) {
    let service = unsafe { &*handle.cast::<Service>() };

    let (id, current) = service.open.get().unwrap();
    service.open.set(Some((id, current.rotate_left(7) ^ x)));
}

unsafe extern "C" fn finish(handle: *mut c_void, id: u64, commit: bool) -> u64 {
    let service = unsafe { &*handle.cast::<Service>() };

    let Some((owner, staged)) = service.open.get() else {
        return u64::MAX;
    };
    if owner != id {
        return u64::MAX;
    }
    service.open.set(None);
    if commit {
        service.value.set(staged);
    }
    service.value.get()
}

#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    destroy,
    begin,
    stage,
    finish,
};
