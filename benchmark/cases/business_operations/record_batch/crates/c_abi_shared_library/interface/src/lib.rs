//! String views borrow host storage for the duration of the call.
#[repr(C)]
pub struct Text {
    pub data: *const u8,
    pub len: usize,
}

impl Text {
    pub fn view(text: &str) -> Self {
        Self {
            data: text.as_ptr(),
            len: text.len(),
        }
    }
}

#[repr(C)]
pub struct Record {
    pub id: u64,
    pub paths: *const Text,
    pub len: usize,
}
