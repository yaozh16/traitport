//! Call-scoped UTF-8 borrows travel separately from user-encoded value bytes.
use super::{CallBuffer, ScalarTable};
use crate::abi::Slice;
use core::str;

#[repr(transparent)]
pub struct Utf8View<'a>(Slice<'a, u8>);

impl<'a> Utf8View<'a> {
    #[inline]
    pub fn new(text: &'a str) -> Self {
        Self(Slice::new(text.as_bytes()))
    }

    #[inline]
    pub fn as_str(&self) -> &'a str {
        // The constructor accepts valid UTF-8 and carries its immutable borrow.
        unsafe { str::from_utf8_unchecked(self.0.as_slice()) }
    }
}

type TextCall<R> =
    unsafe extern "C" fn(*mut (), usize, Slice<'_, u8>, Slice<'_, Utf8View<'_>>) -> R;

#[repr(C)]
pub struct TextTable {
    pub base: ScalarTable,
    pub layout: extern "C" fn() -> Slice<'static, u8>,
    pub call: TextCall<CallBuffer>,
    pub call_scalar: TextCall<u64>,
}

/// One pair of entries per top-level text method, in declaration order.
#[repr(C)]
pub struct TextMethod {
    pub call: TextCall<CallBuffer>,
    pub call_scalar: TextCall<u64>,
}

/// Keep the header size independent of the provider's method count.
#[repr(C)]
pub struct TextMethodTable {
    pub base: TextTable,
    pub methods: extern "C" fn() -> Slice<'static, TextMethod>,
}
