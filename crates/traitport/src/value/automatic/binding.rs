//! Immutable interface bindings and compact owners of plugin state.
use super::{MethodBinding, ScalarCall};
use crate::value::ValueTable;
use core::{borrow::Borrow, marker::PhantomData};

/// Immutable metadata negotiated once for an interface.
#[repr(C)]
#[derive(Clone)]
pub struct ValueBinding<'lib, const N: usize> {
    // Scalar calls need only a single indexed load on the native path.
    pub native: [Option<super::NativeCall>; N],
    pub table: &'lib ValueTable,
    pub automatic: [Option<MethodBinding>; N],
    pub call_scalar: Option<ScalarCall>,
}

/// Standard bindings share metadata when pointer atomics are available.
#[cfg(target_has_atomic = "ptr")]
pub type ValueBindings<'lib, const N: usize> = alloc::sync::Arc<ValueBinding<'lib, N>>;
#[cfg(not(target_has_atomic = "ptr"))]
pub type ValueBindings<'lib, const N: usize> = ValueBinding<'lib, N>;

/// The pointer keeps opaque objects local to their thread. The binding borrows the image.
#[repr(C)]
pub struct BoundValue<
    'lib,
    const N: usize,
    B: Borrow<ValueBinding<'lib, N>> = ValueBindings<'lib, N>,
> {
    pub pointer: *mut (),
    pub binding: B,
    private: PhantomData<&'lib ()>,
}

impl<'lib, const N: usize, B: Borrow<ValueBinding<'lib, N>>> BoundValue<'lib, N, B> {
    /// # Safety
    /// The binding must contain a validated factory and its matching destruction entry.
    pub unsafe fn new(binding: B) -> Self {
        Self {
            pointer: (binding.borrow().table.create)(),
            binding,
            private: PhantomData,
        }
    }
}

impl<'lib, const N: usize, B: Borrow<ValueBinding<'lib, N>>> Drop for BoundValue<'lib, N, B> {
    fn drop(&mut self) {
        // Every binding keeps the originating image alive through this call.
        unsafe { (self.binding.borrow().table.destroy)(self.pointer) };
    }
}
