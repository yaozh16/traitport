//! An opaque service handle and its provider's operation table.
use std::ffi::c_void;

#[repr(C)]
pub struct Factory {
    pub create: extern "C" fn() -> *mut c_void,
    pub destroy: unsafe extern "C" fn(*mut c_void),
    pub descriptor: unsafe extern "C" fn(handle: *mut c_void) -> i32,
    pub signal: unsafe extern "C" fn(handle: *mut c_void),
    pub drain: unsafe extern "C" fn(handle: *mut c_void) -> u64,
}
