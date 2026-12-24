//! Carry the committed value and one optional staged transaction inside the guest.
#[derive(Default)]
pub struct Backend {
    value: u64,
    open: Option<(u64, u64)>,
}
#[no_mangle]
pub extern "C" fn create() -> *mut Backend {
    Box::into_raw(Box::default())
}

// Only the owner of this live backend may invoke a method, one call at a time.
#[no_mangle]
pub unsafe extern "C" fn begin(service: *mut Backend, id: u64) -> u32 {
    let service = unsafe { &mut *service };
    if service.open.is_some() {
        return 0;
    }
    service.open = Some((id, service.value));
    1
}
#[no_mangle]
pub unsafe extern "C" fn stage(service: *mut Backend, x: u64) {
    let (_, current) = unsafe { &mut *service }.open.as_mut().unwrap();
    *current = current.rotate_left(7) ^ x;
}
#[no_mangle]
pub unsafe extern "C" fn finish(service: *mut Backend, id: u64, commit: u32) -> u64 {
    let service = unsafe { &mut *service };
    let Some((owner, staged)) = service.open else {
        return u64::MAX;
    };
    if owner != id {
        return u64::MAX;
    }
    service.open = None;
    if commit != 0 {
        service.value = staged;
    }
    service.value
}
#[no_mangle]
pub unsafe extern "C" fn destroy(service: *mut Backend) {
    drop(unsafe { Box::from_raw(service) });
}
