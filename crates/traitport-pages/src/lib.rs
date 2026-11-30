//! An opt-in Linux allocator for applications with large contiguous buffers.
#![cfg(target_os = "linux")]
#![deny(unsafe_op_in_unsafe_fn)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::ptr::{self, null_mut};

/// Delegate small allocations to the system and request transparent huge pages for large ones.
///
/// Use the target's `/sys/kernel/mm/transparent_hugepage/hpage_pmd_size` in bytes.
/// The kernel chooses the physical backing. Each Rust image can select its own allocator.
///
/// ```
/// use traitport_pages::HugePageAllocator;
///
/// // This deployment reports a 2 MiB huge page size.
/// #[global_allocator]
/// static ALLOCATOR: HugePageAllocator = HugePageAllocator::new(2 * 1024 * 1024);
/// ```
pub struct HugePageAllocator {
    granule: usize,
    length_alignment: usize,
}

impl HugePageAllocator {
    /// Use a dedicated mapping for requests of at least `huge_page_bytes`.
    ///
    /// # Panics
    /// Panics if the supplied byte count is zero or is not a power of two.
    pub const fn new(huge_page_bytes: usize) -> Self {
        assert!(huge_page_bytes.is_power_of_two());
        Self {
            granule: huge_page_bytes,
            length_alignment: 1,
        }
    }

    /// Round the length of each dedicated mapping up to a full huge page.
    /// A partially used last huge page can then back the end of the allocation.
    /// Its unused bytes count toward resident memory if the kernel installs that page.
    pub const fn round_up_mappings(mut self) -> Self {
        self.length_alignment = self.granule;
        self
    }

    fn mapping_length(&self, size: usize) -> usize {
        // A valid Layout fits in isize::MAX, so rounding to a usize power of two fits.
        size.next_multiple_of(self.length_alignment)
    }

    fn map(&self, layout: Layout) -> *mut u8 {
        // mmap returns a base-page-aligned address. Reserve enough extra virtual
        // space for any such address to contain an aligned, page-rounded payload.
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
        if !page.is_power_of_two() {
            return null_mut();
        }
        let alignment = layout.align().max(self.granule).max(page);
        let Some(len) = self
            .mapping_length(layout.size())
            .checked_next_multiple_of(page)
        else {
            return null_mut();
        };
        let Some(total) = len.checked_add(alignment - page) else {
            return null_mut();
        };
        let base = unsafe {
            libc::mmap(
                null_mut(),
                total,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if base == libc::MAP_FAILED {
            return null_mut();
        }

        let prefix = base.addr().wrapping_neg() & (alignment - 1);
        let aligned = base.cast::<u8>().wrapping_add(prefix);
        let suffix = total - prefix - len;
        // On failure, release only the portion that this call still owns.
        if base.is_null() || (prefix != 0 && unsafe { libc::munmap(base, prefix) } != 0) {
            unsafe { libc::munmap(base, total) };
            return null_mut();
        }
        if suffix != 0 && unsafe { libc::munmap(aligned.wrapping_add(len).cast(), suffix) } != 0 {
            unsafe { libc::munmap(aligned.cast(), total - prefix) };
            return null_mut();
        }
        // A declined hint leaves a valid anonymous mapping with ordinary pages.
        unsafe { libc::madvise(aligned.cast(), len, libc::MADV_HUGEPAGE) };
        aligned
    }
}

// SAFETY: The immutable size threshold selects the same backing at release as at
// allocation. Mapped ranges are private, disjoint, and aligned to the requested layout.
unsafe impl GlobalAlloc for HugePageAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size() >= self.granule {
            self.map(layout)
        } else {
            unsafe { System.alloc(layout) }
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if layout.size() >= self.granule {
            self.map(layout) // Anonymous pages start at zero.
        } else {
            unsafe { System.alloc_zeroed(layout) }
        }
    }

    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        if layout.size() >= self.granule {
            // Linux rounds the mapped length to its native base page boundary.
            unsafe { libc::munmap(address.cast(), self.mapping_length(layout.size())) };
        } else {
            unsafe { System.dealloc(address, layout) };
        }
    }

    unsafe fn realloc(&self, address: *mut u8, old: Layout, size: usize) -> *mut u8 {
        if old.size() < self.granule && size < self.granule {
            return unsafe { System.realloc(address, old, size) };
        }
        if old.size() >= self.granule
            && size >= self.granule
            && self.mapping_length(old.size()) == self.mapping_length(size)
        {
            // The original mapping already owns this entire range at the required alignment.
            return address;
        }
        // GlobalAlloc's realloc contract supplies a valid new layout with the original alignment.
        let new = unsafe { Layout::from_size_align_unchecked(size, old.align()) };
        let result = unsafe { self.alloc(new) };
        if !result.is_null() {
            unsafe {
                ptr::copy_nonoverlapping(address, result, old.size().min(size));
                self.dealloc(address, old);
            }
        }
        result
    }
}
