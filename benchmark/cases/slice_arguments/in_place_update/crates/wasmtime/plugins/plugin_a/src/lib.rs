//! Framework adapter for this implementation's in-place update workload.
mod business;
use business::Calibration;
#[no_mangle]
pub extern "C" fn create(offset: u64) -> *mut Calibration {
    Box::into_raw(Box::new(Calibration::new(offset)))
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut Calibration) {
    drop(unsafe { Box::from_raw(state) });
}
#[no_mangle]
pub extern "C" fn allocate_input(length: usize) -> *mut u64 {
    Box::into_raw(vec![0u64; length].into_boxed_slice()).cast()
}
#[no_mangle]
pub unsafe extern "C" fn free_input(input: *mut u64, length: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(input, length)) });
}
#[no_mangle]
pub unsafe extern "C" fn apply(state: *const Calibration, values: *mut u64, length: usize) {
    unsafe { &*state }.apply(unsafe { std::slice::from_raw_parts_mut(values, length) });
}
