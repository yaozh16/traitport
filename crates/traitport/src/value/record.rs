//! Bind native record layouts once and borrow typed slices for one plugin call.
use super::{AbiValue, CallBuffer};
use crate::abi::Slice;
use alloc::vec::Vec;
use core::{marker::PhantomData, mem, slice};

/// A value whose immutable native representation can be shared across plugin images.
/// Derive this on a concrete `#[repr(C)]` record with `Copy` fields implementing
/// this trait. The derive also implements the ordinary field-based `AbiValue` codec.
/// Mark an interface argument `#[traitport(borrow)] rows: &[Row]`, export with
/// `export!(record_slices; ...)`, and bind with the generated `TraitRecordModule`.
/// A plugin can export `single_record_view` to pass a method's sole record view
/// directly to a host using the generated `TraitSingleRecordModule`. Methods with
/// multiple views and previous plugins use the ordinary record binding.
/// With `word_record_requests` and `TraitWordRecordModule`, the host can also
/// pass a single independent, fixed-width argument of 1–8 bytes in one integer. Each
/// method uses the previous binding when the two codecs do not agree on a width.
/// This opt-in module and each object store one extra pointer per interface method.
/// Older plugins and different native layouts use ordinary value transmission.
///
/// # Safety
/// Equal layout descriptions must allow either type's valid elements to be
/// borrowed as the other, including their alignment, stride, field offsets,
/// validity and shared-reference invariants. Fields must be free of pointers,
/// references, ownership and interior mutability. Replacing encoding and decoding with a
/// shared borrow must preserve field values and any observable codec effects.
/// The description must be deterministic, self-delimiting and independent of
/// the image and call. Use the derive for structures.
pub unsafe trait AbiRecord: AbiValue + Copy + Send + Sync + 'static {
    #[doc(hidden)]
    fn describe_layout(layout: &mut RecordLayout);
}

/// Prefix encoding of the actual recursive native layout, used only at bind time.
#[derive(Default)]
pub struct RecordLayout(Vec<u8>);

impl RecordLayout {
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }

    fn word(&mut self, value: usize) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }

    fn header<T>(&mut self, tag: u8) {
        self.0.push(tag);
        self.word(mem::size_of::<T>());
        self.word(mem::align_of::<T>());
    }

    pub fn structure<T>(&mut self, fields: usize) {
        self.header::<T>(17);
        self.word(fields);
    }

    pub fn field<T: AbiRecord>(&mut self, offset: usize) {
        self.word(offset);
        T::describe_layout(self);
    }

    pub fn method(&mut self, arguments: usize, exclusive: bool, independent: bool) {
        self.word(arguments);
        self.0.push(u8::from(exclusive));
        self.0.push(u8::from(independent));
    }

    pub fn encoded_argument(&mut self) {
        self.0.push(0);
    }

    pub fn text_argument(&mut self) {
        self.0.push(2);
    }

    pub fn slice_argument<T: AbiRecord>(&mut self) {
        self.0.push(1);
        T::describe_layout(self);
    }
}

// Each primitive has distinct validity and field semantics even at equal widths.
macro_rules! scalars {
    ($($ty:ty => $tag:literal),*) => {$(
        unsafe impl AbiRecord for $ty {
            fn describe_layout(layout: &mut RecordLayout) {
                layout.header::<Self>($tag);
            }
        }
    )*};
}
scalars!(u8 => 0, u16 => 1, u32 => 2, u64 => 3, u128 => 4,
         i8 => 5, i16 => 6, i32 => 7, i64 => 8, i128 => 9,
         f32 => 10, f64 => 11, usize => 12, isize => 13, bool => 14, () => 15);

// Arrays are consecutive elements including when the element size or length is zero.
unsafe impl<T: AbiRecord, const N: usize> AbiRecord for [T; N] {
    fn describe_layout(layout: &mut RecordLayout) {
        layout.header::<Self>(16);
        layout.word(N);
        T::describe_layout(layout);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordView<'a> {
    pointer: *const (),
    len: usize,
    borrow: PhantomData<&'a ()>,
}

impl<'a> RecordView<'a> {
    #[inline]
    pub fn new<T: AbiRecord>(values: &'a [T]) -> Self {
        Self {
            pointer: values.as_ptr().cast(),
            len: values.len(),
            borrow: PhantomData,
        }
    }

    /// # Safety
    /// The original element and `T` must have identical verified record layouts.
    #[inline]
    pub unsafe fn as_slice<T: AbiRecord>(&self) -> &[T] {
        // The source slice supplies provenance, length and alignment, including for ZSTs.
        unsafe { slice::from_raw_parts(self.pointer.cast(), self.len) }
    }

    /// # Safety
    /// The matched argument must have come from a host `str`'s UTF-8 bytes.
    pub unsafe fn as_str(&self) -> &str {
        unsafe { core::str::from_utf8_unchecked(self.as_slice::<u8>()) }
    }
}

type RecordCall<R> =
    unsafe extern "C" fn(*mut (), usize, Slice<'_, u8>, Slice<'_, RecordView<'_>>) -> R;

#[repr(C)]
pub struct RecordCalls {
    pub layout: extern "C" fn() -> CallBuffer,
    pub call: RecordCall<CallBuffer>,
    pub call_scalar: RecordCall<u64>,
}

#[repr(C)]
pub struct RecordTable<Base> {
    pub base: Base,
    pub records: RecordCalls,
}

type SingleRecordCall<R> = unsafe extern "C" fn(*mut (), usize, Slice<'_, u8>, RecordView<'_>) -> R;

#[repr(C)]
pub struct SingleRecordCalls {
    pub call: SingleRecordCall<CallBuffer>,
    pub call_scalar: SingleRecordCall<u64>,
}

/// The extended header owns all callbacks and the matching factory.
#[repr(C)]
pub struct SingleRecordTable<Base> {
    pub base: RecordTable<Base>,
    pub single: SingleRecordCalls,
}

/// Keep a validated table paired with the factory or object from that same image.
pub struct RecordBinding<'lib, B, Calls = RecordCalls> {
    base: B,
    table: Option<&'lib Calls>,
}

impl<'lib, B, Calls> RecordBinding<'lib, B, Calls> {
    /// # Safety
    /// The base must belong to this table, with the interface and native layout
    /// validated for the binding that will use it.
    pub unsafe fn new(base: B, table: Option<&'lib Calls>) -> Self {
        Self { base, table }
    }
    pub fn table(&self) -> Option<&'lib Calls> {
        self.table
    }
    pub fn base(&self) -> &B {
        &self.base
    }
    /// # Safety
    /// Only forward a trait call. Do not replace the base or its transport state.
    pub unsafe fn base_mut(&mut self) -> &mut B {
        &mut self.base
    }
}
