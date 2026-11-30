//! Unary callbacks that a plugin object can retain within a host registration scope.
use core::{
    cell::UnsafeCell,
    marker::PhantomData,
    mem::{align_of, needs_drop, size_of, MaybeUninit},
};

type Capture = MaybeUninit<[*mut (); 2]>;
// The first word is opaque for inline captures and a closure pointer for borrowed ones.
// Foreign adapters must copy it without interpreting uninitialized bytes or losing
// pointer provenance. Only the matching borrowed adapter reads it as a pointer.
#[repr(C)]
union CaptureWord {
    context: *mut (),
}
type Invoke = unsafe extern "C" fn(CaptureWord, u64, *const Capture) -> u64;

/// A thread-bound callback from a u64 to a u64.
///
/// A scoped factory takes ownership of this callback. It may call it through
/// object destruction, while the registration scope and all captured images
/// remain live. Calls stay on the registration thread and must not unwind.
///
/// The `traitport.u64-callback@2` layout is two opaque pointer-aligned capture words
/// followed by a C entry. That entry receives a copy of the first word, the
/// input and the original capture address. Inline callbacks use the original
/// storage so interior mutation survives each call.
#[repr(C)]
pub struct U64Callback<'a> {
    capture: UnsafeCell<Capture>,
    invoke: Invoke,
    borrow: PhantomData<&'a dyn Fn(u64) -> u64>,
}

impl U64Callback<'_> {
    /// Run the registered callback on the calling thread.
    #[inline]
    pub fn call(&self, input: u64) -> u64 {
        // Forward the borrowed context directly. Inline callbacks use the original storage
        // so interior mutations still affect the retained closure rather than a copy.
        let capture = self.capture.get();
        unsafe { (self.invoke)(capture.cast::<CaptureWord>().read(), input, capture) }
    }
}

/// A source of callbacks of one concrete closure type for one registration scope.
pub struct U64Callbacks<F> {
    inline: Invoke,
    borrowed: Invoke,
    closure: PhantomData<fn(F) -> F>,
}

impl<F: Fn(u64) -> u64> U64Callbacks<F> {
    /// Keep the callback adapters in use until the scope and all its reachable registrations end.
    /// One scope can register many different instances of the same closure type.
    pub fn scope<R>(run: impl FnOnce(&Self) -> R) -> R {
        #[cfg_attr(
            all(target_arch = "aarch64", target_os = "linux", not(miri)),
            unsafe(link_section = ".text.hot.traitport.callback")
        )]
        unsafe extern "C" fn invoke_inline<F: Fn(u64) -> u64>(
            _: CaptureWord,
            input: u64,
            capture: *const Capture,
        ) -> u64 {
            #[cfg(all(target_arch = "aarch64", target_os = "linux", not(miri)))]
            unsafe {
                // Align the entry to 64 bytes without executing padding on the callback path.
                core::arch::asm!(
                    ".subsection 1",
                    ".p2align 6",
                    ".previous",
                    options(nomem, nostack, preserves_flags)
                );
            }
            // The source selects the adapter for the stored type. UnsafeCell permits interior mutation.
            (unsafe { &*capture.cast::<F>() })(input)
        }
        #[cfg_attr(
            all(target_arch = "aarch64", target_os = "linux", not(miri)),
            unsafe(link_section = ".text.hot.traitport.callback")
        )]
        unsafe extern "C" fn invoke_borrowed<F: Fn(u64) -> u64>(
            context: CaptureWord,
            input: u64,
            _: *const Capture,
        ) -> u64 {
            #[cfg(all(target_arch = "aarch64", target_os = "linux", not(miri)))]
            unsafe {
                // Align the entry to 64 bytes without executing padding on the callback path.
                core::arch::asm!(
                    ".subsection 1",
                    ".p2align 6",
                    ".previous",
                    options(nomem, nostack, preserves_flags)
                );
            }
            // borrow initializes the first word with a live reference to F.
            (unsafe { &*context.context.cast::<F>() })(input)
        }
        run(&Self {
            inline: invoke_inline::<F>,
            borrowed: invoke_borrowed::<F>,
            closure: PhantomData,
        })
    }

    /// Borrow a closure, including its captures, for the registration.
    pub fn borrow<'a>(&'a self, callback: &'a F) -> U64Callback<'a> {
        // A reference fits the capture and has no destructor.
        unsafe { self.store(callback, self.borrowed) }
    }

    /// Move the closure into two pointer-aligned words if it fits and needs no destructor.
    /// On rejection the caller receives the original closure.
    pub fn try_inline<'a>(&'a self, callback: F) -> Result<U64Callback<'a>, F>
    where
        F: 'a,
    {
        if size_of::<F>() > size_of::<Capture>()
            || align_of::<F>() > align_of::<Capture>()
            || needs_drop::<F>()
        {
            return Err(callback);
        }
        Ok(unsafe { self.store(callback, self.inline) })
    }

    // T must fit the capture, need no destructor and match the selected origin adapter.
    unsafe fn store<'a, T: 'a>(&'a self, callback: T, invoke: Invoke) -> U64Callback<'a> {
        let mut capture = Capture::uninit();
        unsafe { capture.as_mut_ptr().cast::<T>().write(callback) };
        U64Callback {
            capture: UnsafeCell::new(capture),
            invoke,
            borrow: PhantomData,
        }
    }
}

/// Host policy for an immutable pair of numerical registration parameters.
pub trait U64PairHandler {
    /// Handle an event using this registration's parameters.
    fn call(first: u64, second: u64, input: u64) -> u64;
}

/// A registered scalar callback whose two u64 parameters cross the call boundary by value.
/// The `traitport.u64-pair-callback@1` layout stores the first parameter, second
/// parameter and C entry in that order. The entry receives both parameters and
/// the event. Registrations may call through destruction on their owning thread,
/// before the scope ends or the handler's image unloads. Calls must not unwind.
#[repr(C)]
pub struct U64PairCallback<'a> {
    first: u64,
    second: u64,
    invoke: extern "C" fn(u64, u64, u64) -> u64,
    borrow: PhantomData<&'a dyn Fn(u64) -> u64>,
}

impl U64PairCallback<'_> {
    /// Invoke the registered handler on the calling thread.
    #[inline]
    pub fn call(&self, input: u64) -> u64 {
        (self.invoke)(self.first, self.second, input)
    }
}

/// A source of numeric callbacks sharing one host handler within a registration scope.
pub struct U64PairCallbacks {
    invoke: extern "C" fn(u64, u64, u64) -> u64,
}

impl U64PairCallbacks {
    /// Bind registrations to this scope. Keep the handler's image loaded until it returns.
    /// Implement [U64PairHandler], then call `scope::<Handler, _>`. Inside the
    /// scope, [Self::bind] supplies each registration's two numeric parameters.
    pub fn scope<H: U64PairHandler, R>(run: impl FnOnce(&Self) -> R) -> R {
        extern "C" fn invoke<H: U64PairHandler>(first: u64, second: u64, input: u64) -> u64 {
            H::call(first, second, input)
        }
        run(&Self {
            invoke: invoke::<H>,
        })
    }

    /// Register one initialized pair with the scope's handler.
    #[inline]
    pub fn bind(&self, first: u64, second: u64) -> U64PairCallback<'_> {
        U64PairCallback {
            first,
            second,
            invoke: self.invoke,
            borrow: PhantomData,
        }
    }
}
