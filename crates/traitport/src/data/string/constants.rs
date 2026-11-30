//! Inline bytes occupy the same two words as a heap pointer and capacity.
pub(super) const INLINE_CAPACITY: usize = 2 * core::mem::size_of::<usize>();
pub(super) const HEAP_FLAG: usize = 1 << (usize::BITS - 1);
