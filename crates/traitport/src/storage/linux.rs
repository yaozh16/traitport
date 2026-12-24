//! Allocator and panic handler for independently linked Linux no_std providers.
use crate::data::linux_alloc;
use core::alloc::{GlobalAlloc, Layout};

pub struct LibcAllocator;

// SAFETY: use the same raw libc allocation pair as the stable Unix containers.
unsafe impl GlobalAlloc for LibcAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { linux_alloc::allocate(layout) }
    }

    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        unsafe { linux_alloc::deallocate(address, layout) };
    }
}

pub fn abort() -> ! {
    unsafe extern "C" {
        #[link_name = "abort"]
        fn libc_abort() -> !;
    }
    unsafe { libc_abort() }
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
        // Rust's test harness links std and supplies its own panic handler.
        #[cfg(not(test))]
        const _: () = {
            #[global_allocator]
            static ALLOCATOR: $crate::__private::LibcAllocator = $crate::__private::LibcAllocator;

            #[panic_handler]
            fn panic(_: &::core::panic::PanicInfo<'_>) -> ! {
                $crate::__private::abort()
            }

            // Prebuilt core and alloc can retain unwind references even in
            // an aborting cdylib. ARM EHABI uses a different signature.
            #[cfg(all(panic = "abort", target_env = "gnu", not(target_arch = "arm")))]
            mod unwind {
                use ::core::ffi::{c_int, c_void};

                #[link(name = "gcc_s")]
                unsafe extern "C" {}

                // Keep this abort-only personality private to the plugin.
                ::core::arch::global_asm!(".hidden rust_eh_personality");
                #[unsafe(no_mangle)]
                unsafe extern "C" fn rust_eh_personality(
                    _: c_int,
                    _: c_int,
                    _: u64,
                    _: *mut c_void,
                    _: *mut c_void,
                ) -> c_int {
                    $crate::__private::abort()
                }
            }
        };
    };
}
