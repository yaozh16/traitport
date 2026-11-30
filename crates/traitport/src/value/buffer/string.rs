//! Carry the UTF-8 invariant of an owned String through a typed plugin return.
use super::payload::{PayloadBuffer, PayloadTable};
use crate::{abi::Slice, AbiValueView};
use alloc::string::String;

/// Representation for values whose canonical byte payload is a UTF-8 string.
/// Conversions must preserve the ordinary codec's bytes, view and observable effects.
pub struct StringPayloadCodec<T: AbiValueView> {
    pub into_string: fn(T) -> String,
    pub view: fn(&str) -> &T::View,
}

/// A uniquely owned, immutable UTF-8 payload released by its originating image.
#[repr(transparent)]
pub struct StringPayload(PayloadBuffer);

impl StringPayload {
    pub fn new(value: String) -> Self {
        Self(PayloadBuffer::new(value.into_bytes()))
    }

    #[inline]
    pub fn as_str(&self) -> &str {
        // Only a String can construct this carrier. Its bytes stay immutable until drop.
        unsafe { core::str::from_utf8_unchecked(self.0.as_slice()) }
    }
}

pub type StringPayloadCall = unsafe extern "C" fn(*mut (), usize, Slice<'_, u8>) -> StringPayload;

#[repr(C)]
pub struct StringPayloadTable {
    pub base: PayloadTable,
    pub methods: extern "C" fn() -> Slice<'static, Option<StringPayloadCall>>,
}
