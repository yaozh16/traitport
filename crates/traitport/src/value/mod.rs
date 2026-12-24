//! Portable value encoding for ordinary Rust data across independently built images.
mod automatic;
#[cfg(all(feature = "loader", target_has_atomic = "ptr"))]
pub(crate) use automatic::BindingCache;
mod buffer;
mod implementations;
mod record;
mod request;
mod text;
mod word;
use alloc::{string::String, vec::Vec};
pub use automatic::{
    encode_scalar, native_field, send_reply, AutomaticMethod, AutomaticTable, BoundValue,
    ImageBinding, InlineCodec, InlineReply, MethodBinding, MethodBindings, NativeType, ReplyMode,
    ScalarCall, ScalarTable, ValueBinding, ValueBindings,
};
pub use buffer::payload::{
    PayloadBinding, PayloadBuffer, PayloadCodec, PayloadKind, PayloadTable, StringPayloadBinding,
};
pub use buffer::string::{
    StringPayload, StringPayloadCall, StringPayloadCodec, StringPayloadTable,
};
pub use buffer::{CallBuffer, ValueOwner, ValueTable};
pub use record::{
    AbiRecord, RecordBinding, RecordCalls, RecordLayout, RecordTable, RecordView,
    SingleRecordCalls, SingleRecordTable,
};
pub use request::{argument_width, request_stack_size, write_argument, SliceElement};
pub use text::{TextMethod, TextMethodTable, TextTable, Utf8View};
pub use word::{word_request_width, WordRecordBinding, WordRecordCalls, WordRecordTable};

/// A value that can be reconstructed in the receiving image's allocator.
///
/// Derive this for records. Descriptors include the complete field structure.
/// Without matching native contracts, shared borrows are value snapshots and
/// owned arguments and results are reconstructed in the receiving allocator.
/// Ordinary binding automatically lends or moves types with matching `NATIVE`
/// contracts, including `AbiOwned` records built from `traitport::data` containers.
/// Trait implementations must not unwind across their extern C entry points
/// (a panic there aborts). Borrowed returns and mutable argument borrows are not
/// supported. Plugin objects remain tied to the loaded library:
///
/// ```compile_fail,E0505
/// use traitport::{interface, Library};
/// #[interface(id = "example.values", version = 1)]
/// trait Values { fn text(&self) -> String; }
/// fn release(library: Library) {
///     let object = ValuesModule::bind(library.module()).unwrap().create();
///     drop(library);
///     let _ = object.text();
/// }
/// ```
///
/// Encoding is little endian, lengths are u64, and no Rust object layout crosses
/// the boundary. Implementations must agree on the encoding for a descriptor.
pub trait AbiValue: Sized {
    /// Direct transfer capability. Ordinary binding chooses it only when both
    /// images advertise the same complete native contract for the method.
    const NATIVE: Option<NativeType<Self>> = None;
    /// Whether this codec may run with other arguments stored separately.
    /// Encoding must only append this value's bytes, independent of the existing
    /// output. Decoding must consume only this value, independent of later bytes.
    const INDEPENDENT_ENCODING: bool = false;

    /// Optional byte width and writer for one fixed-width request argument.
    /// The writer receives exactly this many initialized bytes. It must produce
    /// the same bytes and observable effects as appending the value with
    /// `encode`, independently of the preceding arguments.
    const FIXED_ARGUMENT: Option<(usize, fn(&Self, &mut [u8]))> = None;

    /// Optional fixed-width encoding for a scalar reply. The low bytes of the
    /// returned word must match the complete ordinary little-endian encoding.
    /// The width must be constant for the type and between zero and eight bytes inclusive.
    #[doc(hidden)]
    const SCALAR_RETURN: Option<(usize, fn(&Self) -> u64)> = None;

    /// Tagged scalar return transport, negotiated independently of Rust layout.
    #[doc(hidden)]
    const INLINE_RETURN: Option<InlineCodec<Self>> = InlineCodec::scalar();

    /// Exact encoded length when cheaply known, including all wire prefixes.
    /// The provider may use this hint to size a fresh reply. Returning `None`
    /// uses ordinary buffer growth. Encoding still produces all bytes and effects.
    /// The query must have no observable effects and may be skipped.
    fn reply_size(&self) -> Option<usize> {
        None
    }

    fn descriptor() -> String;
    fn encode(&self, output: &mut Vec<u8>);
    fn decode(input: &mut &[u8]) -> Self;

    /// Decode consecutive elements while preserving every scalar codec effect.
    fn decode_vec(input: &mut &[u8], count: usize) -> Vec<Self> {
        (0..count).map(|_| Self::decode(input)).collect()
    }

    /// Append consecutive elements without a length prefix. An override must
    /// produce the same bytes and codec effects as calling `encode` on each
    /// value in order, including when the output already contains other fields.
    fn encode_slice(values: &[Self], output: &mut Vec<u8>) {
        for value in values {
            value.encode(output);
        }
    }
}

/// A read-only view of a value in its canonical reply buffer.
///
/// Annotate a value-interface method with `#[traitport(view = with_label)]` to
/// add a callback method to the ordinary `TraitObject`. Its original method
/// still returns an owned value. The host can use an existing plugin unchanged.
/// The callback runs in the host and the provider releases its reply afterwards.
/// For strings and byte vectors, `export!(payload_returns; LabelsModule => Store)`
/// also exports an entry that returns the original allocation. The host opts in with
/// `LabelsPayloadModule::bind`; it can use the same callback with older plugins.
///
/// ```
/// use traitport::{interface, Root};
/// #[interface(id = "example.label", version = 1)]
/// trait Labels {
///     #[traitport(view = with_label)]
///     fn label(&self) -> String;
/// }
/// #[derive(Default)]
/// struct Store;
/// impl Labels for Store { fn label(&self) -> String { "ready".into() } }
/// let root = Root::new(&[const { LabelsModule::export::<Store>() }]);
/// let labels = LabelsModule::bind(unsafe { root.module() }).unwrap().create();
/// assert!(labels.with_label(|s| s.starts_with("rea")));
/// ```
///
/// Implement this for a custom codec when its encoded bytes support a borrowed
/// representation. Consume and validate the same wire value as `AbiValue::decode`.
pub trait AbiValueView: AbiValue {
    type View: ?Sized;
    /// Opt in when the canonical value is a u64 length followed by owned bytes.
    /// Export with `export!(payload_returns; InterfaceModule => Provider)` and
    /// bind `InterfacePayloadModule` to borrow the provider's original allocation
    /// within the generated view callback. Older plugins use canonical reply views.
    const PAYLOAD: Option<PayloadCodec<Self>> = None;
    /// Optional conversion through an owned Rust string. Both ends must support
    /// this contract to project from valid UTF-8 without scanning the bytes again.
    const STRING_PAYLOAD: Option<StringPayloadCodec<Self>> = None;
    fn decode_view<'a>(input: &mut &'a [u8]) -> &'a Self::View;
}

/// Read a fixed portion of a generated call payload.
#[doc(hidden)]
#[inline]
pub fn take<'a>(input: &mut &'a [u8], count: usize) -> &'a [u8] {
    let (head, tail) = input.split_at(count);
    *input = tail;
    head
}

/// Borrow a length-prefixed UTF-8 argument for the lifetime of its request.
#[doc(hidden)]
pub fn decode_str<'a>(input: &mut &'a [u8]) -> &'a str {
    core::str::from_utf8(<Vec<u8> as AbiValueView>::decode_view(input)).unwrap()
}
