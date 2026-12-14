//! Immutable interface bindings and compact owners of plugin state.
use super::{MethodBinding, ScalarCall};
use crate::value::ValueTable;
use core::marker::PhantomData;

/// Host metadata shared by every object created from one negotiated interface.
#[repr(C)]
#[derive(Clone)]
pub struct ValueBinding<'lib, const N: usize> {
    // Scalar calls need only a single indexed load on the native path.
    pub native: [Option<super::NativeCall>; N],
    pub table: &'lib ValueTable,
    pub automatic: [Option<MethodBinding>; N],
    pub call_scalar: Option<ScalarCall>,
}

/// Targets without pointer atomics keep an independent copy of immutable metadata.
#[cfg(target_has_atomic = "ptr")]
pub type ValueBindings<'lib, const N: usize> = alloc::sync::Arc<ValueBinding<'lib, N>>;
#[cfg(not(target_has_atomic = "ptr"))]
pub type ValueBindings<'lib, const N: usize> = ValueBinding<'lib, N>;

/// The pointer keeps opaque objects local to their thread. The binding borrows the image.
#[repr(C)]
pub struct BoundValue<'lib, const N: usize> {
    pub pointer: *mut (),
    pub binding: ValueBindings<'lib, N>,
    private: PhantomData<&'lib ()>,
}

impl<'lib, const N: usize> BoundValue<'lib, N> {
    /// # Safety
    /// The binding must contain a validated factory and its matching destruction entry.
    pub unsafe fn new(binding: ValueBindings<'lib, N>) -> Self {
        Self {
            pointer: (binding.table.create)(),
            binding,
            private: PhantomData,
        }
    }
}

impl<const N: usize> Drop for BoundValue<'_, N> {
    fn drop(&mut self) {
        // State is destroyed while its shared binding and image borrow are still alive.
        unsafe { (self.binding.table.destroy)(self.pointer) };
    }
}
