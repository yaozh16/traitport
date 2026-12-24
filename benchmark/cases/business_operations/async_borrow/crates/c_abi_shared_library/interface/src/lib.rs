//! Keep opaque task state in the plugin and lend each poll its own wake callback.
use std::ffi::c_void;

pub type Wake = unsafe extern "C" fn(*const c_void);
#[repr(C)]
pub struct Task {
    pub state: *mut c_void,
    pub poll: unsafe extern "C" fn(*mut c_void, Wake, *const c_void, *mut u64) -> bool,
    pub release: unsafe extern "C" fn(*mut c_void),
}
