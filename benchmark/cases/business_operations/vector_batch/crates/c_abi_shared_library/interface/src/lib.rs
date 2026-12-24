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

// Ownership of the rows travels with their lengths and the provider's release entry.
#[repr(C)]
pub struct Row {
    pub values: *mut f32,
    pub len: usize,
}
#[repr(C)]
pub struct Matrix {
    pub rows: *mut Row,
    pub count: usize,
    pub release: unsafe extern "C" fn(*mut Row, usize),
}
