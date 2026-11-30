//! Negotiate direct calls once, without interpreting unverified Rust layouts.
mod scalar;
use super::{AbiValue, CallBuffer};
use crate::abi::Slice;
use alloc::string::String;
use core::marker::PhantomData;
pub use scalar::{encode_scalar, ScalarCall, ScalarTable};

/// A native representation whose ownership may cross independently built images.
/// Custom codecs stay encoded unless they explicitly establish this contract.
pub struct NativeType<T> {
    describe: fn() -> String,
    marker: PhantomData<fn() -> T>,
}

impl<T> NativeType<T> {
    /// Describe a representation that can be borrowed and moved across images.
    ///
    /// # Safety
    /// Equal descriptors must guarantee equal layout, validity, recursive ownership,
    /// allocation domains and destruction behavior, independent of compiler versions.
    /// Values must remain usable and destructible after the originating image unloads.
    /// Direct transfer must have the same value semantics and observable codec effects
    /// as encoding and decoding. No originating code pointer may escape in a value.
    /// The descriptor must include every condition needed for these guarantees.
    pub const unsafe fn new(describe: fn() -> String) -> Self {
        Self {
            describe,
            marker: PhantomData,
        }
    }

    pub fn descriptor(&self) -> String {
        (self.describe)()
    }
}

/// Descriptors are length framed so nested contracts cannot collide by concatenation.
#[doc(hidden)]
pub fn native_field<T: AbiValue>(schema: &mut String) -> Option<()> {
    use core::fmt::Write;
    let description = T::NATIVE?.descriptor();
    write!(schema, "{}:{};", description.len(), description).unwrap();
    Some(())
}

/// Reply representation selected independently of argument transport at bind time.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReplyMode {
    /// Wire value 0: initialize a canonical CallBuffer in the supplied output storage.
    Encoded,
    /// Wire value 1: move one native result into the supplied output storage.
    Native,
    /// Wire value 2: return the canonical scalar in a u64 and ignore output storage.
    Word,
}

/// An erased native entry. Generated callers restore the method's C signature
/// after matching its argument count, representations and ownership contracts.
/// Each argument occupies one address parameter between the state and reply.
/// The restored signature takes state, the ordered argument addresses, output
/// storage and ReplyMode, and returns u64. A zero-argument method omits argument
/// addresses. Borrowed records use their original addresses. Text and slices
/// use addresses of C pointer-length views. Owned inputs point to ManuallyDrop
/// storage in the caller and are consumed by one read in the provider.
/// The adapter executes the business method once in every reply mode.
pub type NativeCall = unsafe extern "C" fn();
/// Canonical arguments with the same independently selected reply contract as NativeCall.
pub type EncodedCall = unsafe extern "C" fn(*mut (), Slice<'_, u8>, *mut (), ReplyMode) -> u64;

/// Native argument and result capabilities for one method in declaration order.
/// A matching canonical interface alone does not authorize native pointer casts.
#[repr(C)]
pub struct AutomaticMethod {
    pub arguments: extern "C" fn() -> CallBuffer,
    /// None denotes no native result capability, independently of an empty descriptor.
    pub result: Option<extern "C" fn() -> CallBuffer>,
    pub native: Option<NativeCall>,
    pub encoded: EncodedCall,
}

/// The value interface's `automatic@3` directory entry.
/// The ScalarTable prefix contains the fixed ValueTable. Binding checks that
/// table's canonical description before inspecting this method slice, then
/// matches each native contract before restoring the generated C function type.
#[repr(C)]
pub struct AutomaticTable {
    pub base: ScalarTable,
    pub methods: extern "C" fn() -> Slice<'static, AutomaticMethod>,
}

#[derive(Clone, Copy)]
pub struct MethodBinding {
    pub native: Option<NativeCall>,
    pub encoded: EncodedCall,
    reply: ReplyMode,
}

// Shared ownership preserves Send/Sync for module bindings. Targets without
// pointer atomics retain the original array storage and thread guarantees.
#[cfg(target_has_atomic = "ptr")]
pub type MethodBindings<const N: usize> = alloc::sync::Arc<[Option<MethodBinding>; N]>;
#[cfg(not(target_has_atomic = "ptr"))]
pub type MethodBindings<const N: usize> = [Option<MethodBinding>; N];

impl AutomaticMethod {
    /// Match argument and result contracts independently before any native cast.
    pub fn bind<R: AbiValue>(&self, arguments: Option<String>) -> MethodBinding {
        let native = arguments.and_then(|expected| {
            let actual = (self.arguments)();
            if actual.as_slice() == expected.as_bytes() {
                self.native
            } else {
                None
            }
        });
        let reply = if R::SCALAR_RETURN.is_some() {
            ReplyMode::Word
        } else if R::NATIVE
            .zip(self.result)
            .is_some_and(|(native, describe)| {
                describe().as_slice() == native.descriptor().as_bytes()
            })
        {
            ReplyMode::Native
        } else {
            ReplyMode::Encoded
        };
        MethodBinding {
            native,
            encoded: self.encoded,
            reply,
        }
    }
}

impl MethodBinding {
    /// # Safety
    /// This binding must have been negotiated for R. The adapter must initialize
    /// exactly one result in the selected representation, or return its word.
    #[inline]
    pub unsafe fn receive<R: AbiValue>(&self, call: impl FnOnce(*mut (), ReplyMode) -> u64) -> R {
        if let Some((width, _)) = R::SCALAR_RETURN {
            let word = call(core::ptr::null_mut(), ReplyMode::Word);
            return R::decode(&mut &word.to_le_bytes()[..width]);
        }
        if self.reply == ReplyMode::Native {
            let mut value = core::mem::MaybeUninit::<R>::uninit();
            call(value.as_mut_ptr().cast(), ReplyMode::Native);
            return unsafe { value.assume_init() };
        }
        let mut buffer = core::mem::MaybeUninit::<CallBuffer>::uninit();
        call(buffer.as_mut_ptr().cast(), ReplyMode::Encoded);
        let buffer = unsafe { buffer.assume_init() };
        R::decode(&mut buffer.as_slice())
    }
}

/// # Safety
/// Native mode requires matching R layouts and ownership contracts. The output
/// must point to disjoint, aligned uninitialized R or CallBuffer storage as selected.
#[inline]
pub unsafe fn send_reply<R: AbiValue>(value: R, output: *mut (), mode: ReplyMode) -> u64 {
    match mode {
        ReplyMode::Word => encode_scalar(&value),
        ReplyMode::Native => {
            unsafe { output.cast::<R>().write(value) };
            0
        }
        ReplyMode::Encoded => {
            let buffer = CallBuffer::new(CallBuffer::encode_bytes(&value));
            unsafe { output.cast::<CallBuffer>().write(buffer) };
            0
        }
    }
}
