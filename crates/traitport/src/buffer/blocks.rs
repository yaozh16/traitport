//! Stable aligned blocks for private states with a shared allocation lifetime.
use super::LayoutBuffer;
use alloc::vec::Vec;
use core::{alloc::Layout, ptr::NonNull};

// Limit unused space after growth. Exceptional layouts receive their own exact allocation.
const MAX_SHARED_BYTES: usize = 64 * 1024;

#[derive(Default)]
pub(super) struct Blocks {
    allocations: Vec<LayoutBuffer>,
    cursor: Option<NonNull<u8>>,
    remaining: usize,
    next_size: usize,
}

impl Blocks {
    pub(super) fn allocate(&mut self, layout: Layout) -> *mut () {
        let size = layout.size().max(1);
        if let Some(cursor) = self.cursor {
            let padding = cursor.as_ptr().align_offset(layout.align());
            if padding <= self.remaining && size <= self.remaining - padding {
                // The allocation holds the padding and the whole state, including its last byte.
                let start = unsafe { cursor.add(padding) };
                self.cursor = Some(unsafe { start.add(size) });
                self.remaining -= padding + size;
                return start.as_ptr().cast();
            }
        }
        if size > MAX_SHARED_BYTES || layout.align() > MAX_SHARED_BYTES {
            let block = LayoutBuffer::new(size, layout.align());
            let address = block.as_ptr();
            self.allocations.push(block);
            return address;
        }

        let capacity = self.next_size.max(size);
        let shared = Layout::from_size_align(capacity, layout.align()).unwrap();
        // If speculative capacity is unavailable, request only the bytes needed by this state.
        let block = LayoutBuffer::try_allocate(shared)
            .unwrap_or_else(|| LayoutBuffer::new(size, layout.align()));
        let address = block.address;
        let capacity = block.layout.size();
        self.allocations.push(block);
        self.cursor = Some(unsafe { address.add(size) });
        self.remaining = capacity - size;
        self.next_size = (capacity * 2).min(MAX_SHARED_BYTES);
        address.as_ptr().cast()
    }
}
