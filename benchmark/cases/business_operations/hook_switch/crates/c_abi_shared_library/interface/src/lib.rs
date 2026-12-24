//! The payload holds either the replacement value or the denial code.
#[repr(u8)]
pub enum Action {
    Allow,
    Deny,
    Rewrite,
}

#[repr(C)]
pub struct Decision {
    pub action: Action,
    pub value: u64,
}
