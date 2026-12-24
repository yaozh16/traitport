//! A single-owner event. The receiver releases the payload using the sender's callback.
#[repr(C)]
pub struct Event {
    pub id: u64,
    pub data: *mut u8,
    pub len: usize,
    pub release: unsafe extern "C" fn(*mut u8, usize),
}
#[repr(C)]
pub struct Receipt {
    pub accepted: bool,
    pub value: u64,
}
