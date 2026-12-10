//! Call payloads release their allocation in the image that created it.
pub mod payload;
pub mod string;
use alloc::{boxed::Box, vec::Vec};
use core::{marker::PhantomData, slice};

#[repr(C)]
pub struct CallBuffer {
    data: *mut u8,
    len: usize,
    release: unsafe extern "C" fn(*mut u8, usize),
}
impl CallBuffer {
    /// Keep encoding and allocation outside native reply adapters.
    ///
    /// # Safety
    /// Output must point to aligned, uninitialized CallBuffer storage.
    #[inline(never)]
    pub(super) unsafe fn send_encoded<T: super::AbiValue>(value: T, output: *mut ()) -> u64 {
        let buffer = Self::new(Self::encode_bytes(&value));
        unsafe { output.cast::<Self>().write(buffer) };
        0
    }

    /// Encode one complete reply before handing its bytes to the originating image's release callback.
    #[inline]
    pub fn encode_bytes<T: super::AbiValue>(value: &T) -> Vec<u8> {
        let mut bytes = Vec::new();
        if let Some(size) = value.reply_size() {
            // The encoder remains authoritative if the allocation hint cannot be met.
            let _ = bytes.try_reserve_exact(size);
        }
        value.encode(&mut bytes);
        bytes
    }

    pub fn new(bytes: Vec<u8>) -> Self {
        unsafe extern "C" fn release(data: *mut u8, len: usize) {
            // The exact originating allocation is reconstructed in its own image.
            unsafe {
                drop(Box::from_raw(core::ptr::slice_from_raw_parts_mut(
                    data, len,
                )))
            };
        }
        let len = bytes.len();
        // Transfer ownership before extracting the pointer. Moving a live Box
        // into forget after borrowing its pointer can invalidate that borrow.
        Self {
            data: Box::into_raw(bytes.into_boxed_slice()).cast::<u8>(),
            len,
            release,
        }
    }
    pub fn matches(&self, expected: &[u8]) -> bool {
        self.as_slice() == expected
    }
    pub fn as_slice(&self) -> &[u8] {
        unsafe { slice::from_raw_parts(self.data, self.len) }
    }
}
impl Drop for CallBuffer {
    fn drop(&mut self) {
        unsafe { (self.release)(self.data, self.len) }
    }
}

/// Fixed transport table. It contains no user-defined Rust layouts.
/// The `traitport-values-le-v1` directory selects this table. `describe` returns
/// the ordered method and recursive value descriptions for exact matching.
/// Argument bytes are canonical little-endian values. The provider creates
/// and destroys its state, and each returned CallBuffer releases its bytes in
/// the image that allocated them.
#[doc(hidden)]
#[repr(C)]
pub struct ValueTable {
    pub describe: extern "C" fn() -> CallBuffer,
    pub create: extern "C" fn() -> *mut (),
    pub destroy: unsafe extern "C" fn(*mut ()),
    pub call: unsafe extern "C" fn(*mut (), usize, crate::__private::Slice<'_, u8>) -> CallBuffer,
}

/// Retains the image borrow and prevents accidental Send/Sync for opaque state.
#[doc(hidden)]
pub struct ValueOwner<'lib> {
    pub pointer: *mut (),
    pub table: &'lib ValueTable,
    pub lifetime: PhantomData<&'lib ()>,
}
impl Drop for ValueOwner<'_> {
    fn drop(&mut self) {
        unsafe { (self.table.destroy)(self.pointer) }
    }
}
