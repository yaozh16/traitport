//! An opaque service handle and its provider's operation table.
use std::ffi::c_void;

#[repr(C)]
pub struct Factory {
    pub create: extern "C" fn() -> *mut c_void,
    pub destroy: unsafe extern "C" fn(*mut c_void),
    pub write: unsafe extern "C" fn(
        handle: *mut c_void,
        values: *const u64,
        count: usize,
        atomic: bool,
    ) -> u64,
}
