//! Allocate each encoded report independently in guest memory until release.
mod business;
mod constants;
mod report;
mod wire;
use report::Report;
#[no_mangle]
pub extern "C" fn create() -> u32 {
    Box::into_raw(Box::new(0u64)) as u32
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: u32) {
    unsafe { drop(Box::from_raw(state as *mut u64)) };
}
#[no_mangle]
pub extern "C" fn build(_: u32, request: u64) -> u64 {
    let report = business::build(request);
    let bytes = wire::encode(&report).into_boxed_slice();
    let len = bytes.len() as u64;
    let pointer = Box::into_raw(bytes) as *mut u8 as u32;
    (len << 32) | u64::from(pointer)
}
#[no_mangle]
pub unsafe extern "C" fn release(pointer: u32, len: u32) {
    let slice = std::ptr::slice_from_raw_parts_mut(pointer as *mut u8, len as usize);
    unsafe { drop(Box::from_raw(slice)) };
}
