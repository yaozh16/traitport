//! Exercise alignment, zeroed memory and preservation across a size change.
use super::LibcAllocator;
use core::alloc::{GlobalAlloc, Layout};

#[test]
fn allocations_keep_alignment_and_contents_as_they_resize() {
    for align in [1, 8, 16, 64, 128, 4096] {
        let small = Layout::from_size_align(37, align).unwrap();
        let large = Layout::from_size_align(4099, align).unwrap();
        unsafe {
            let original = LibcAllocator.alloc_zeroed(small);
            assert!(!original.is_null() && original.addr() % align == 0);
            let bytes = core::slice::from_raw_parts_mut(original, small.size());
            assert!(bytes.iter().all(|&b| b == 0));
            bytes.fill(173);
            let grown = LibcAllocator.realloc(original, small, large.size());
            assert!(!grown.is_null() && grown.addr() % align == 0);
            assert!(core::slice::from_raw_parts(grown, small.size())
                .iter()
                .all(|&b| b == 173));
            let shrunk = LibcAllocator.realloc(grown, large, small.size());
            assert!(!shrunk.is_null() && shrunk.addr() % align == 0);
            assert!(core::slice::from_raw_parts(shrunk, small.size())
                .iter()
                .all(|&b| b == 173));
            LibcAllocator.dealloc(shrunk, small);
        }
    }
}
