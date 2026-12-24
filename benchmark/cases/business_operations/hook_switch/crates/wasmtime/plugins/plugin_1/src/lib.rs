//! Return a pre-hook decision with an optional full-width payload.
#[no_mangle]
pub extern "C" fn allocate() -> *mut u64 {
    Box::into_raw(Box::new(0))
}

#[no_mangle]
pub unsafe extern "C" fn before(value: u64, reply: *mut u64) -> u32 {
    // A pass leaves the caller's result slot untouched.
    match value % 8 {
        0 => {
            unsafe { *reply = value };
            2
        }
        1 => {
            unsafe { *reply = value ^ 71 };
            1
        }
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn release(reply: *mut u64) {
    drop(unsafe { Box::from_raw(reply) });
}
