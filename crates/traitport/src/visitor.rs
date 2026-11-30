//! Synchronous text callbacks between independently compiled native components.

use crate::value::Utf8View;
use core::marker::PhantomData;

/// An exclusive borrow of a callback that can consume successive UTF-8 strings.
///
/// Pass this by value to a native interface. The provider may call [Self::visit]
/// zero or more times before returning. Each string can refer to temporary or
/// object-owned storage. Copy the text inside the callback to keep it longer.
/// A panic escaping the callback aborts the process at the C boundary.
/// Calls execute on the caller's thread. Reentry must not acquire a lock that
/// the provider is holding while it invokes the visitor.
///
/// The `traitport.text-visitor@1` wire layout is a context pointer followed by a C
/// entry taking that pointer and a UTF-8 pointer-length view. The context stays
/// live for the native method call, and each text borrow ends when [Self::visit] returns.
#[repr(C)]
pub struct TextVisitor<'a> {
    context: *mut (),
    call: unsafe extern "C" fn(*mut (), Utf8View<'_>),
    borrow: PhantomData<&'a mut ()>,
}

impl<'a> TextVisitor<'a> {
    #[inline]
    pub fn new<F: FnMut(&str)>(callback: &'a mut F) -> Self {
        unsafe extern "C" fn invoke<F: FnMut(&str)>(context: *mut (), text: Utf8View<'_>) {
            // new stores exactly this F. The exclusive visitor serializes access to it.
            unsafe { (&mut *context.cast::<F>())(text.as_str()) }
        }
        Self {
            context: core::ptr::from_mut(callback).cast(),
            call: invoke::<F>,
            borrow: PhantomData,
        }
    }

    #[inline]
    pub fn visit(&mut self, text: &str) {
        // The callback borrows the supplied string only until this call returns.
        unsafe { (self.call)(self.context, Utf8View::new(text)) }
    }
}
