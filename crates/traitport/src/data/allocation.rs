//! Allocate stable container storage outside replaceable Rust global allocators.
use alloc::string::String;
use core::alloc::Layout;

pub(crate) struct Allocation;

impl Allocation {
    pub const STABLE: bool = cfg!(any(unix, windows));

    pub fn descriptor() -> String {
        platform::descriptor()
    }

    /// Allocate a nonempty, checked layout or invoke the allocation error handler.
    pub fn allocate(layout: Layout) -> *mut u8 {
        let pointer = unsafe { platform::allocate(layout) };
        if pointer.is_null() {
            alloc::alloc::handle_alloc_error(layout);
        }
        pointer
    }

    /// # Safety
    /// The pointer must own an allocation from this domain with this exact layout.
    pub unsafe fn deallocate(pointer: *mut u8, layout: Layout) {
        unsafe { platform::deallocate(pointer, layout) };
    }
}

#[cfg(unix)]
pub(crate) mod platform {
    use super::*;
    use core::{ffi::c_void, mem, ptr};

    #[link(name = "c")]
    unsafe extern "C" {
        fn malloc(size: usize) -> *mut c_void;
        fn free(pointer: *mut c_void);
        fn posix_memalign(pointer: *mut *mut c_void, alignment: usize, size: usize) -> i32;
    }

    pub fn descriptor() -> String {
        // Address equality identifies the actual resolved allocator, including interposition.
        alloc::format!(
            "unix-libc@1:{:x}:{:x}:{:x}",
            malloc as *const () as usize,
            free as *const () as usize,
            posix_memalign as *const () as usize,
        )
    }

    pub unsafe fn allocate(layout: Layout) -> *mut u8 {
        if layout.align() <= mem::size_of::<*mut c_void>() {
            return unsafe { malloc(layout.size()).cast() };
        }
        let mut pointer = ptr::null_mut();
        if unsafe { posix_memalign(&mut pointer, layout.align(), layout.size()) } == 0 {
            pointer.cast()
        } else {
            ptr::null_mut()
        }
    }

    pub unsafe fn deallocate(pointer: *mut u8, _: Layout) {
        unsafe { free(pointer.cast()) };
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use core::{ffi::c_void, mem, ptr};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetProcessHeap() -> *mut c_void;
        fn HeapAlloc(heap: *mut c_void, flags: u32, size: usize) -> *mut c_void;
        fn HeapFree(heap: *mut c_void, flags: u32, pointer: *mut c_void) -> i32;
    }

    pub fn descriptor() -> String {
        alloc::format!(
            "windows-process-heap@1:{:x}:{:x}:{:x}:{:x}",
            unsafe { GetProcessHeap() } as usize,
            GetProcessHeap as *const () as usize,
            HeapAlloc as *const () as usize,
            HeapFree as *const () as usize,
        )
    }

    pub unsafe fn allocate(layout: Layout) -> *mut u8 {
        let alignment = layout.align().max(mem::align_of::<*mut u8>());
        let prefix = mem::size_of::<*mut u8>();
        let size = layout
            .size()
            .checked_add(prefix)
            .and_then(|size| size.checked_add(alignment - 1))
            .filter(|&size| size <= isize::MAX as usize)
            .expect("stable vector capacity overflow");
        let base = unsafe { HeapAlloc(GetProcessHeap(), 0, size) }.cast::<u8>();
        if base.is_null() {
            return ptr::null_mut();
        }
        // Keep the original heap pointer immediately before the aligned storage.
        let after_prefix = unsafe { base.add(prefix) };
        let aligned = unsafe { after_prefix.add(after_prefix.align_offset(alignment)) };
        unsafe { aligned.sub(prefix).cast::<*mut u8>().write(base) };
        aligned
    }

    pub unsafe fn deallocate(pointer: *mut u8, _: Layout) {
        let base = unsafe {
            pointer
                .sub(mem::size_of::<*mut u8>())
                .cast::<*mut u8>()
                .read()
        };
        unsafe { HeapFree(GetProcessHeap(), 0, base.cast()) };
    }
}

#[cfg(not(any(unix, windows)))]
mod platform {
    use super::*;

    pub fn descriptor() -> String {
        String::from("local-rust-allocation@1")
    }

    pub unsafe fn allocate(layout: Layout) -> *mut u8 {
        unsafe { alloc::alloc::alloc(layout) }
    }

    pub unsafe fn deallocate(pointer: *mut u8, layout: Layout) {
        unsafe { alloc::alloc::dealloc(pointer, layout) };
    }
}
