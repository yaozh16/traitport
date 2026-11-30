//! Allocator and panic handler for independently linked Linux no_std providers.
use core::{
    alloc::{GlobalAlloc, Layout},
    ffi::c_void,
    mem::size_of,
    ptr,
};

// A dynamically linked no_std musl cdylib must request libc itself.
#[cfg(target_env = "musl")]
#[link(name = "c")]
unsafe extern "C" {}

pub struct LibcAllocator;

// SAFETY: both allocation paths return suitably aligned, disjoint storage owned by free.
unsafe impl GlobalAlloc for LibcAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.align() <= size_of::<*mut c_void>() {
            return unsafe { libc::malloc(layout.size()).cast() };
        }
        // The larger power-of-two alignment is a multiple of sizeof(void *).
        let mut address = ptr::null_mut();
        if unsafe { libc::posix_memalign(&mut address, layout.align(), layout.size()) } == 0 {
            address.cast()
        } else {
            ptr::null_mut()
        }
    }

    unsafe fn dealloc(&self, address: *mut u8, _: Layout) {
        unsafe { libc::free(address.cast()) };
    }
}

pub fn abort() -> ! {
    unsafe { libc::abort() }
}

#[cfg(test)]
mod tests;

/// Install a libc-backed global allocator and an aborting panic handler in a Linux provider.
///
/// Invoke once in the final `#![no_std]` cdylib. Build it independently with
/// ThinLTO and `panic = "abort"`. Enable TraitPort's `linux-plugin-runtime` feature with
/// `default-features = false`. The interface crate and provider dependencies
/// must also support building without `std`.
#[macro_export]
macro_rules! linux_plugin_runtime {
    () => {
        const _: () = {
            #[global_allocator]
            static ALLOCATOR: $crate::__private::LibcAllocator = $crate::__private::LibcAllocator;

            #[panic_handler]
            fn panic(_: &::core::panic::PanicInfo<'_>) -> ! {
                $crate::__private::abort()
            }
        };
    };
}
