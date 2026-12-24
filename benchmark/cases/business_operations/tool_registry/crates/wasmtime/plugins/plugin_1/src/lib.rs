//! Export owned specifications with an ID pair followed by the UTF-8 name.
use std::io::Write;

#[no_mangle]
pub extern "C" fn describe(id: u64, variant: u64) -> u64 {
    let executor = if variant == 1 && id == 31 { 0 } else { id };
    let suffix = if variant == 0 && id == 31 { 0 } else { id };
    let mut bytes = Vec::with_capacity(23);
    bytes.extend_from_slice(&id.to_le_bytes());
    bytes.extend_from_slice(&executor.to_le_bytes());
    write!(bytes, "tool-{suffix}").unwrap();
    let len = bytes.len();
    let ptr = Box::into_raw(bytes.into_boxed_slice()) as *mut u8 as u32;
    ((len as u64) << 32) | u64::from(ptr)
}

// Release exactly the block returned by describe, including failed registrations.
#[no_mangle]
pub unsafe extern "C" fn release(ptr: *mut u8, len: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
}
