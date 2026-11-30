//! Own inline bytes or process-allocated bytes in a three-word C layout.
use super::constants::{HEAP_FLAG, INLINE_CAPACITY};
use crate::data::{allocation::Allocation, Vec};
use core::{mem, ptr, slice};

#[repr(C)]
#[derive(Clone, Copy)]
struct Heap {
    pointer: *mut u8,
    capacity: usize,
}

#[repr(C)]
union Bytes {
    inline: [u8; INLINE_CAPACITY],
    heap: Heap,
}

#[repr(C)]
pub(super) struct Storage {
    bytes: Bytes,
    // Inline lengths have a clear high bit. Heap lengths set it. Allocations
    // cannot exceed isize::MAX, so this bit never overlaps a valid byte length.
    length: usize,
}

// Bytes have exclusive ownership and contain no image-local callbacks.
unsafe impl Send for Storage {}
unsafe impl Sync for Storage {}

impl Storage {
    #[inline]
    pub const fn new() -> Self {
        Self {
            bytes: Bytes {
                inline: [0; INLINE_CAPACITY],
            },
            length: 0,
        }
    }

    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        if capacity <= INLINE_CAPACITY {
            Self::new()
        } else {
            Self::from_vec(Vec::with_capacity(capacity))
        }
    }

    #[inline]
    fn is_heap(&self) -> bool {
        self.length & HEAP_FLAG != 0
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.length & !HEAP_FLAG
    }

    #[inline]
    pub fn capacity(&self) -> usize {
        if self.is_heap() {
            unsafe { self.bytes.heap.capacity }
        } else {
            INLINE_CAPACITY
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        let pointer = if self.is_heap() {
            unsafe { self.bytes.heap.pointer.cast_const() }
        } else {
            unsafe { self.bytes.inline.as_ptr() }
        };
        unsafe { slice::from_raw_parts(pointer, self.len()) }
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        let pointer = if self.is_heap() {
            unsafe { self.bytes.heap.pointer }
        } else {
            unsafe { self.bytes.inline.as_mut_ptr() }
        };
        unsafe { slice::from_raw_parts_mut(pointer, self.len()) }
    }

    #[inline]
    pub fn truncate(&mut self, length: usize) {
        self.length = (self.length & HEAP_FLAG) | length;
    }

    #[inline]
    pub fn reserve(&mut self, additional: usize) {
        if additional > self.capacity() - self.len() {
            self.grow(additional);
        }
    }

    #[cold]
    #[inline(never)]
    fn grow(&mut self, additional: usize) -> *mut u8 {
        // Allocate once for either storage form. Saturation sends overflow to
        // the vector's checked layout, before changing the original string.
        let capacity = self
            .len()
            .saturating_add(additional)
            .max(self.capacity().saturating_mul(2));
        let mut bytes = Vec::with_capacity(capacity);
        bytes.extend_from_slice(self.as_slice());
        *self = Self::from_vec(bytes);
        // from_vec always installs heap storage. Return the first spare byte
        // so append need not resolve storage or retain a length across growth.
        unsafe { self.bytes.heap.pointer.add(self.len()) }
    }

    #[inline]
    pub fn extend_from_slice(&mut self, value: &[u8]) {
        let length = self.len();
        let pointer = if value.len() > self.capacity() - length {
            self.grow(value.len())
        } else {
            let base = if self.is_heap() {
                unsafe { self.bytes.heap.pointer }
            } else {
                unsafe { self.bytes.inline.as_mut_ptr() }
            };
            unsafe { base.add(length) }
        };
        // Growth preserves length and supplies the new address. Otherwise the
        // existing capacity covers the copy. Safe callers cannot alias storage.
        unsafe { ptr::copy_nonoverlapping(value.as_ptr(), pointer, value.len()) };
        self.length += value.len();
    }

    #[inline]
    pub fn from_vec(bytes: Vec<u8>) -> Self {
        // Preserve explicitly reserved capacity and heap addresses on conversion.
        let (pointer, length, capacity) = bytes.into_raw_parts();
        Self {
            bytes: Bytes {
                heap: Heap { pointer, capacity },
            },
            length: length | HEAP_FLAG,
        }
    }

    #[inline]
    pub fn into_vec(self) -> Vec<u8> {
        if self.is_heap() {
            let value = mem::ManuallyDrop::new(self);
            let heap = unsafe { value.bytes.heap };
            unsafe { Vec::from_raw_parts(heap.pointer, value.len(), heap.capacity) }
        } else {
            Vec::from(self.as_slice())
        }
    }

    pub fn descriptor() -> alloc::string::String {
        alloc::format!(
            "inline-string-storage@1:{}:{}:{}:{}:{}:{}:{}:{}:{}",
            mem::size_of::<Self>(),
            mem::align_of::<Self>(),
            mem::offset_of!(Self, bytes),
            mem::offset_of!(Self, length),
            mem::offset_of!(Heap, pointer),
            mem::offset_of!(Heap, capacity),
            INLINE_CAPACITY,
            HEAP_FLAG,
            Allocation::descriptor(),
        )
    }
}

impl Drop for Storage {
    #[inline]
    fn drop(&mut self) {
        if self.is_heap() {
            let heap = unsafe { self.bytes.heap };
            // Reuse the vector's allocation domain and zero-capacity handling.
            drop(unsafe { Vec::from_raw_parts(heap.pointer, self.len(), heap.capacity) });
        }
    }
}
