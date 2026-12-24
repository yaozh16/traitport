//! Keep the queue cursor inside the plugin across warm-up and measurement.
#[no_mangle]
pub extern "C" fn create() -> *mut u64 {
    Box::into_raw(Box::new(0))
}

// The host supplies the live cursor returned by create for each query.
#[no_mangle]
pub unsafe extern "C" fn active(cursor: *mut u64) -> u32 {
    let cursor = unsafe { &mut *cursor };
    *cursor = cursor.wrapping_add(1);
    ((*cursor >> 1) & 1) as u32
}

#[no_mangle]
pub unsafe extern "C" fn pending(cursor: *const u64) -> u32 {
    (unsafe { *cursor } & 1) as u32
}

#[no_mangle]
pub unsafe extern "C" fn destroy(cursor: *mut u64) {
    drop(unsafe { Box::from_raw(cursor) });
}
