//! Apply updates to one guest backend. A zero update aborts the batch.
#[derive(Default)]
pub struct Backend {
    value: u64,
    input: [u64; 8],
}
#[no_mangle]
pub extern "C" fn create() -> *mut Backend {
    Box::into_raw(Box::default())
}

// The input storage belongs to this service until destroy.
#[no_mangle]
pub unsafe extern "C" fn input(service: *mut Backend) -> *mut u64 {
    unsafe { &mut *service }.input.as_mut_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn write(service: *mut Backend, atomic: u32) -> u64 {
    let service = unsafe { &mut *service };
    let mut state = service.value;
    for item in &service.input {
        if *item == 0 {
            return service.value;
        }
        state = state.rotate_left(3) ^ item;
        if atomic == 0 {
            service.value = state;
        }
    }
    service.value = state;
    state
}
#[no_mangle]
pub unsafe extern "C" fn destroy(service: *mut Backend) {
    drop(unsafe { Box::from_raw(service) });
}
