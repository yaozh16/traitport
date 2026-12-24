//! An opaque service handle and its provider's operation table.
use std::ffi::c_void;

#[repr(C)]
pub struct Factory {
    pub create: extern "C" fn() -> *mut c_void,
    pub destroy: unsafe extern "C" fn(*mut c_void),
    pub begin: unsafe extern "C" fn(handle: *mut c_void, id: u64) -> bool,
    pub stage: unsafe extern "C" fn(handle: *mut c_void, x: u64),
    pub finish: unsafe extern "C" fn(handle: *mut c_void, id: u64, commit: bool) -> u64,
}
