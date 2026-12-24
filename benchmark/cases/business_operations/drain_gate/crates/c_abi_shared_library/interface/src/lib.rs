//! An opaque service handle and its provider's operation table.
use std::ffi::c_void;

#[repr(C)]
pub struct Factory {
    pub create: extern "C" fn() -> *mut c_void,
    pub destroy: unsafe extern "C" fn(*mut c_void),
    pub active: unsafe extern "C" fn(handle: *mut c_void) -> usize,
    pub pending: unsafe extern "C" fn(handle: *mut c_void) -> bool,
}
