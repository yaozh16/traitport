//! Call-scoped UTF-8 borrows travel separately from user-encoded value bytes.
use super::{CallBuffer, ScalarTable};
use crate::abi::Slice;
use core::str;

/// A borrowed UTF-8 string for a shared slice argument in a value interface.
///
/// Pass `&[Utf8View<'_>]` to lend both the array and the text for one call.
/// Matching peers read the original bytes. Peers using `&[String]` receive
/// the same strings through the encoded fallback. Keep the backing text alive
/// while using the views. A provider must copy any text it needs to retain.
///
/// ```
/// use traitport::data::Utf8View;
/// let keys = ["one", "二", ""];
/// let views = keys.map(Utf8View::new);
/// assert_eq!(views[1].as_str(), "二");
/// ```
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Utf8View<'a>(Slice<'a, u8>);

impl<'a> Utf8View<'a> {
    /// Borrow a string without copying its bytes.
    #[inline]
    pub fn new(text: &'a str) -> Self {
        Self(Slice::new(text.as_bytes()))
    }

    /// Read the original UTF-8 bytes.
    #[inline]
    pub fn as_bytes(&self) -> &'a [u8] {
        self.0.as_slice()
    }

    /// Read the borrowed string.
    #[inline]
    pub fn as_str(&self) -> &'a str {
        // The constructor accepts valid UTF-8 and carries its immutable borrow.
        unsafe { str::from_utf8_unchecked(self.as_bytes()) }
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
