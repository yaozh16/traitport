//! Transfer a byte allocation with its originating release function and negotiate its interpretation.
use super::{
    string::{StringPayloadCall, StringPayloadTable},
    ValueTable,
};
use crate::{abi::Slice, AbiValueView};
use alloc::vec::Vec;
use core::{mem::ManuallyDrop, slice};

/// Agreed interpretation of the bytes following a canonical u64 byte length.
#[repr(u8)]
#[derive(Clone, Copy)]
pub enum PayloadKind {
    Bytes = 1,
    Utf8 = 2,
}

/// Optional conversion between an owned value and its length-prefixed byte payload.
/// Both operations must preserve the canonical codec's bytes, observable effects and view.
/// The view function must validate its input, including UTF-8 when producing a string.
pub struct PayloadCodec<T: AbiValueView> {
    pub kind: PayloadKind,
    pub into_bytes: fn(T) -> Vec<u8>,
    pub view: fn(&[u8]) -> &T::View,
}

/// The originating image releases the original allocation, including spare capacity.
#[repr(C)]
pub struct PayloadBuffer {
    data: *mut u8,
    len: usize,
    capacity: usize,
    release: unsafe extern "C" fn(*mut u8, usize, usize),
}

impl PayloadBuffer {
    pub fn new(bytes: Vec<u8>) -> Self {
        unsafe extern "C" fn release(data: *mut u8, len: usize, capacity: usize) {
            // These are precisely the raw parts of the Vec in this image.
            unsafe { drop(Vec::from_raw_parts(data, len, capacity)) };
        }
        let mut bytes = ManuallyDrop::new(bytes);
        Self {
            data: bytes.as_mut_ptr(),
            len: bytes.len(),
            capacity: bytes.capacity(),
            release,
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        // The unique owner retains the allocation until after this borrow ends.
        unsafe { slice::from_raw_parts(self.data, self.len) }
    }
}

impl Drop for PayloadBuffer {
    fn drop(&mut self) {
        unsafe { (self.release)(self.data, self.len, self.capacity) }
    }
}

pub type PayloadCall = unsafe extern "C" fn(*mut (), usize, Slice<'_, u8>) -> PayloadBuffer;

#[repr(C)]
pub struct PayloadTable {
    pub base: ValueTable,
    pub kinds: extern "C" fn() -> Slice<'static, u8>,
    pub call: PayloadCall,
}

/// Keeps the base factory or receiver inseparable from the originating payload entry.
pub struct PayloadBinding<'lib, B, K: ?Sized = [u8], S = ()> {
    base: B,
    provider: Option<(&'lib K, PayloadCall)>,
    strings: S,
}

impl<'lib, B> PayloadBinding<'lib, B> {
    /// # Safety
    /// A supplied table must contain the very base factory validated for this interface.
    pub unsafe fn new(base: B, table: Option<&'lib PayloadTable>, methods: usize) -> Self {
        let provider = table.and_then(|table| {
            let kinds = (table.kinds)().as_slice();
            (kinds.len() == methods).then_some((kinds, table.call))
        });
        Self {
            base,
            provider,
            strings: (),
        }
    }
}

/// Both immutable directories have the checked interface's compile-time method count.
pub type StringPayloadBinding<'lib, B, const N: usize> =
    PayloadBinding<'lib, B, [u8; N], Option<&'lib [Option<StringPayloadCall>; N]>>;

impl<'lib, B, const N: usize> StringPayloadBinding<'lib, B, N> {
    /// # Safety
    /// A supplied table must own the validated base factory.
    pub unsafe fn from_byte_table(base: B, table: Option<&'lib PayloadTable>) -> Self {
        let provider = table.and_then(|t| Some(((t.kinds)().as_slice().try_into().ok()?, t.call)));
        Self {
            base,
            provider,
            strings: None,
        }
    }

    /// # Safety
    /// The validated base and both call entries must come from this one export.
    pub unsafe fn with_strings(base: B, table: &'lib StringPayloadTable) -> Self {
        let mut binding = unsafe { Self::from_byte_table(base, Some(&table.base)) };
        binding.strings = (table.methods)().as_slice().try_into().ok();
        binding
    }

    #[inline]
    pub fn string_method(&self, index: usize) -> Option<StringPayloadCall> {
        self.strings?.get(index).copied().flatten()
    }
}

impl<'lib, B, K: AsRef<[u8]> + ?Sized, S: Copy> PayloadBinding<'lib, B, K, S> {
    #[inline]
    pub fn method(&self, index: usize, kind: PayloadKind) -> Option<PayloadCall> {
        let (kinds, call) = self.provider?;
        (kinds.as_ref().get(index) == Some(&(kind as u8))).then_some(call)
    }

    pub fn base(&self) -> &B {
        &self.base
    }

    /// # Safety
    /// Only forward a method call. Keep the receiver paired with its original provider.
    pub unsafe fn base_mut(&mut self) -> &mut B {
        &mut self.base
    }

    /// # Safety
    /// The object must have been constructed by this binding's base factory.
    pub unsafe fn for_object<T>(&self, base: T) -> PayloadBinding<'lib, T, K, S> {
        PayloadBinding {
            base,
            provider: self.provider,
            strings: self.strings,
        }
    }
}
