//! A tool name stays in the provider allocation until the host releases it.
#[repr(C)]
pub struct Spec {
    pub id: u64,
    pub executor: u64,
    pub name: *mut u8,
    pub len: usize,
}
