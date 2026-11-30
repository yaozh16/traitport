//! One empty private-state allocation, owned by the provider that created it.
use super::pool::{Boxed, HeapStorage};
use alloc::boxed::Box;
use core::mem::MaybeUninit;

pub struct Vacant<T>(Box<MaybeUninit<T>>);

impl<T> Vacant<T> {
    #[inline]
    pub fn initialize(storage: Option<Self>, value: T) -> *mut T {
        if let Some(Self(mut allocation)) = storage {
            allocation.write(value);
            Box::into_raw(allocation).cast()
        } else {
            Boxed::store(value)
        }
    }

    /// # Safety
    /// The pointer must own one initialized T from this provider's Box allocator,
    /// with no outstanding borrows. This consumes ownership of that allocation.
    #[inline]
    pub unsafe fn retire(object: *mut T) -> Self {
        let mut allocation = unsafe { Box::from_raw(object.cast::<MaybeUninit<T>>()) };
        // Run all business destructors before the allocation is eligible for reuse.
        unsafe { allocation.assume_init_drop() };
        Self(allocation)
    }
}
