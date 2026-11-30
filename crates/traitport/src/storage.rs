//! One word of relocatable private state, with origin-allocated overflow.

pub(crate) mod cache;
pub(crate) mod pool;

use pool::HeapStorage;

/// A provider state whose observable instance data can be represented by one u64.
///
/// The factory encodes its result once. For every shared method call the same
/// provider decodes that word and borrows the temporary value. Decoding a word
/// produced by the factory must reconstruct equivalent state. Encode values or
/// numeric IDs with an independently managed lifetime. The receiver's address
/// can change on every call, and dropping the handle does not run provider code.
///
/// Enable `#[traitport::interface(u64_state, ...)]` on an interface with only shared
/// instance methods. Implement this trait for the provider and export with
/// `traitport::export!(u64_state; InterfaceModule => Provider)`. The host binds
/// `InterfaceU64Module`. Each encoded word stays paired with its originating
/// method table and image, including when a bound method outlives its object handle.
pub trait U64State: Copy + 'static {
    fn into_u64(self) -> u64;
    fn from_u64(word: u64) -> Self;
}

/// Supplies an ordinary table with one policy for constructing and destroying overflow state.
pub trait OverflowExport<T, Policy: HeapStorage<T>> {
    const EXPORT: crate::abi::Export;
}

#[cfg(all(feature = "linux-plugin-runtime", target_os = "linux"))]
pub(crate) mod linux;

use core::{
    cell::UnsafeCell,
    mem::{align_of, needs_drop, size_of, MaybeUninit},
    ptr,
};

#[repr(C)]
union Slot {
    word: MaybeUninit<usize>,
    heap: *mut (),
}

/// Only the origin plugin interprets the bytes. UnsafeCell preserves the
/// implementation's right to use interior mutability through a shared receiver.
#[repr(transparent)]
pub struct Storage(UnsafeCell<Slot>);

impl Storage {
    const fn fits<T>() -> bool {
        size_of::<T>() <= size_of::<Slot>() && align_of::<T>() <= align_of::<Slot>()
    }

    #[inline]
    pub fn new<T>(value: T) -> Self {
        Self::new_with::<T, pool::Boxed>(value)
    }

    #[inline]
    pub fn new_with<T, Policy: HeapStorage<T>>(value: T) -> Self {
        if Self::fits::<T>() {
            let slot = Self(UnsafeCell::new(Slot {
                word: MaybeUninit::uninit(),
            }));
            // The selected arm provides enough space and alignment for T.
            unsafe { slot.0.get().cast::<T>().write(value) };
            slot
        } else {
            Self(UnsafeCell::new(Slot {
                heap: Policy::store(value).cast(),
            }))
        }
    }

    pub const fn needs_destroy<T>() -> bool {
        !Self::fits::<T>() || needs_drop::<T>()
    }

    /// # Safety
    /// The slot must hold a live T created by new or new_with in this image.
    #[inline]
    pub unsafe fn get<T>(&self) -> &T {
        if Self::fits::<T>() {
            unsafe { &*self.0.get().cast::<T>() }
        } else {
            unsafe { &*(*self.0.get()).heap.cast::<T>() }
        }
    }

    /// # Safety
    /// Same type and origin requirements as get. The borrow must be exclusive.
    #[inline]
    pub unsafe fn get_mut<T>(&mut self) -> &mut T {
        if Self::fits::<T>() {
            unsafe { &mut *self.0.get().cast::<T>() }
        } else {
            unsafe { &mut *(*self.0.get()).heap.cast::<T>() }
        }
    }

    /// # Safety
    /// The slot must own one live T created by new, using the ordinary Box overflow policy.
    pub unsafe extern "C" fn destroy<T>(&mut self) {
        unsafe { self.destroy_with::<T, pool::Boxed>() };
    }

    /// # Safety
    /// The slot must be a live T constructed with new_with using this same policy.
    // Keep this optional entry in the linker's teardown code group. Its position
    // among ordinary functions would otherwise affect adjacent method entries.
    #[traitport_macros::storage_destructor_layout]
    #[inline]
    pub unsafe extern "C" fn destroy_with<T, Policy: HeapStorage<T>>(&mut self) {
        if Self::fits::<T>() {
            unsafe { ptr::drop_in_place(self.0.get().cast::<T>()) };
        } else {
            unsafe { Policy::destroy((*self.0.get()).heap.cast::<T>()) };
        }
    }
}
