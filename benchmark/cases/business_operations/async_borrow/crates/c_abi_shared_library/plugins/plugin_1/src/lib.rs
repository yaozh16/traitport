//! Keep both borrows live across one wake and a second poll.

use std::ffi::c_void;

struct Request {
    data: *const u8,
    len: usize,
    context: *const u64,
    waiting: bool,
}

/// # Safety
/// The caller must lend both inputs until release and serialize all polls.
#[no_mangle]
pub unsafe extern "C" fn invoke(data: *const u8, len: usize, context: *const u64) -> api::Task {
    let request = Box::new(Request {
        data,
        len,
        context,
        waiting: true,
    });
    api::Task {
        state: Box::into_raw(request).cast(),
        poll,
        release,
    }
}

unsafe extern "C" fn poll(
    state: *mut c_void,
    wake: api::Wake,
    waker: *const c_void,
    output: *mut u64,
) -> bool {
    let request = unsafe { &mut *state.cast::<Request>() };
    if request.waiting {
        request.waiting = false;
        unsafe { wake(waker) };
        return false;
    }
    // The second poll reads the two original inputs, with no pre-suspension copy.
    let bytes = unsafe { std::slice::from_raw_parts(request.data, request.len) };
    let start = unsafe { *request.context };
    let value = bytes
        .iter()
        .fold(start, |h, b| h.rotate_left(7) ^ u64::from(*b));
    unsafe { *output = value };
    true
}

unsafe extern "C" fn release(state: *mut c_void) {
    // Drop the task, leaving the borrowed data with the host.
    unsafe { drop(Box::from_raw(state.cast::<Request>())) };
}
