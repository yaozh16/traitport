//! Exercise layout guarantees and ownership across both allocation paths.
#![cfg(target_os = "linux")]

use traitport_pages::HugePageAllocator;
use std::{
    alloc::{GlobalAlloc, Layout},
    mem::MaybeUninit,
    process::Command,
    slice,
};

#[test]
fn allocations_and_resizes_preserve_alignment_bytes_and_zeroing() {
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
    let granule = page * 4;
    let allocator = HugePageAllocator::new(granule);
    for alignment in [1, 8, page, granule * 2] {
        for (before, after) in [
            (3, 27),
            (granule - 1, granule + 1),
            (granule, granule + page + 3),
            (granule + 17, 33),
            (granule * 2, granule),
        ] {
            let old = Layout::from_size_align(before, alignment).unwrap();
            let new = Layout::from_size_align(after, alignment).unwrap();
            unsafe {
                let ptr = allocator.alloc_zeroed(old);
                assert!(!ptr.is_null());
                assert_eq!(ptr.addr() % alignment, 0);
                if before >= granule {
                    assert_eq!(ptr.addr() % granule, 0);
                }
                let bytes = slice::from_raw_parts_mut(ptr, before);
                assert!(bytes.iter().all(|&b| b == 0));
                bytes.fill(83);
                let resized = allocator.realloc(ptr, old, after);
                assert!(!resized.is_null());
                assert_eq!(resized.addr() % alignment, 0);
                if after >= granule {
                    assert_eq!(resized.addr() % granule, 0);
                }
                assert!(slice::from_raw_parts(resized, before.min(after))
                    .iter()
                    .all(|&b| b == 83));
                allocator.dealloc(resized, new);
            }
        }
    }
    // A deployment granule smaller than the native page still meets the Rust layout.
    let allocator = HugePageAllocator::new(1);
    let single = Layout::new::<u8>();
    unsafe {
        let ptr = allocator.alloc(single);
        assert!(!ptr.is_null());
        ptr.write(5);
        assert_eq!(ptr.read(), 5);
        allocator.dealloc(ptr, single);
    }
}

#[test]
fn rounded_mapping_reuses_its_tail_for_growth_and_shrinkage() {
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
    let granule = page * 4;
    let allocator = HugePageAllocator::new(granule).round_up_mappings();
    let small = Layout::from_size_align(granule + 1, 2 * granule).unwrap();
    let large = Layout::from_size_align(2 * granule, small.align()).unwrap();
    unsafe {
        let original = allocator.alloc_zeroed(small);
        assert!(!original.is_null());
        assert_eq!(original.addr() % small.align(), 0);
        original.add(small.size() - 1).write(17);
        let grown = allocator.realloc(original, small, large.size());
        assert_eq!(grown, original);
        assert_eq!(grown.add(small.size() - 1).read(), 17);
        grown.add(large.size() - 1).write(19);
        let shrunk = allocator.realloc(grown, large, small.size());
        assert_eq!(shrunk, grown);
        assert_eq!(shrunk.add(small.size() - 1).read(), 17);
        allocator.dealloc(shrunk, small);
    }
}

#[test]
fn failed_mapping_keeps_both_kinds_of_original_allocation() {
    // Restrict only a dedicated child, then restore its limit before assertions run.
    const CHILD: &str = "TRAITPORT_PAGES_TEST_LIMIT";
    if std::env::var_os(CHILD).is_none() {
        let status = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "failed_mapping_keeps_both_kinds_of_original_allocation",
            ])
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
    let allocator = HugePageAllocator::new(page);
    let small = Layout::new::<u64>();
    let large = Layout::from_size_align(page * 2, page).unwrap();
    unsafe {
        let first = allocator.alloc(small);
        let second = allocator.alloc(large);
        let rounded = HugePageAllocator::new(page * 4).round_up_mappings();
        let partial = Layout::from_size_align(page * 4 + 1, page).unwrap();
        let third = rounded.alloc(partial);
        assert!(!first.is_null() && !second.is_null() && !third.is_null());
        first.write(7);
        second.write(83);
        third.write(31);
        let mut limit = MaybeUninit::uninit();
        assert_eq!(libc::getrlimit(libc::RLIMIT_AS, limit.as_mut_ptr()), 0);
        let limit = limit.assume_init();
        let restricted = libc::rlimit {
            rlim_cur: 0,
            ..limit
        };
        assert_eq!(libc::setrlimit(libc::RLIMIT_AS, &restricted), 0);
        let a = allocator.realloc(first, small, page);
        let b = allocator.realloc(second, large, page * 3);
        let c = rounded.realloc(third, partial, page * 9);
        let kept = third.read();
        let last = third.wrapping_add(page * 7).cast();
        let mut resident = 0;
        let owned = libc::mincore(last, page, &mut resident);
        rounded.dealloc(third, partial);
        // The limit prevents another allocation from reusing the just-released tail.
        let released = libc::mincore(last, page, &mut resident);
        let error = std::io::Error::last_os_error();
        assert_eq!(libc::setrlimit(libc::RLIMIT_AS, &limit), 0);
        assert!(a.is_null() && b.is_null() && c.is_null());
        assert_eq!((first.read(), second.read()), (7, 83));
        assert_eq!(
            (kept, owned, released, error.raw_os_error()),
            (31, 0, -1, Some(libc::ENOMEM))
        );
        allocator.dealloc(first, small);
        allocator.dealloc(second, large);
    }
}
