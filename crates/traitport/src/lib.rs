//! Generated, verified Rust interfaces for independently built native libraries.
#![cfg_attr(not(feature = "loader"), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]

extern crate alloc;
extern crate self as traitport;

mod abi;
mod buffer;
mod callback;
mod collection;
pub mod data;
mod index;
#[cfg(feature = "loader")]
mod loader;
mod origins;
mod storage;
mod value;
mod visitor;

pub use abi::{BindError, Module, Root};
pub use buffer::arena::{StateArena, StateRegion, StateRegions};
pub use callback::{U64Callback, U64Callbacks, U64PairCallback, U64PairCallbacks, U64PairHandler};
pub use collection::ObjectStore;
pub use index::DispatchIndex;
#[cfg(feature = "loader")]
pub use loader::{Library, LoadError};
pub use origins::Origins;
pub use storage::U64State;
pub use traitport_macros::{interface, AbiOwned, AbiRecord, AbiValue};
pub use value::NativeType;
pub use value::{AbiRecord, AbiValue, AbiValueView, PayloadCodec, PayloadKind, StringPayloadCodec};
pub use visitor::{ByteVisitor, TextVisitor};

/// Types used by generated C entry points and dispatch tables.
#[doc(hidden)]
pub mod __private {
    pub use crate::abi::{BatchExport, Export, FoldExport, Root, Slice, SliceMut, U64StateExport};
    pub use crate::buffer::arena::store_in_region;
    pub use crate::buffer::pool::PooledRows;
    pub use crate::buffer::strided::{IndexedStridedRows, StridedRows};
    pub use crate::buffer::{min_inline_words, select_capacity, Buffer, LayoutBuffer};
    pub use crate::collection::method::MixedRows;
    pub use crate::origins::{bind_tags, map_origins, visit_origin, TaggedRows};
    pub use crate::storage::cache::Vacant;
    #[cfg(target_os = "linux")]
    pub use crate::storage::linux::{abort, LibcAllocator};
    pub use crate::storage::pool::{
        Boxed, HeapExport, HeapPool, HeapStorage, IntrusiveHeapPool, Lightweight,
    };
    pub use crate::storage::{OverflowExport, Storage};
    pub use crate::value::{
        argument_width, decode_str, encode_scalar, native_field, request_stack_size, send_reply,
        word_request_width, write_argument, AutomaticMethod, AutomaticTable, BoundValue,
        CallBuffer, ImageBinding, InlineReply, MethodBinding, MethodBindings, NativeType,
        PayloadBinding, PayloadBuffer, PayloadTable, RecordBinding, RecordCalls, RecordLayout,
        RecordTable, RecordView, ReplyMode, ScalarCall, ScalarTable, SingleRecordCalls,
        SingleRecordTable, SliceElement, StringPayload, StringPayloadBinding, StringPayloadCall,
        StringPayloadTable, TextMethod, TextMethodTable, TextTable, Utf8View, ValueBinding,
        ValueBindings, ValueOwner, ValueTable, WordRecordBinding, WordRecordCalls, WordRecordTable,
    };
    pub use alloc::{boxed::Box, string::String, vec::Vec};
}

/// Export one or more implementations from a `cdylib`.
#[macro_export]
macro_rules! export {
    (operations; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_operations::<$implementation>()
        ),+);
    };
    (u64_state; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface as $crate::__private::U64StateExport<$implementation>>::EXPORT
        ),+);
    };
    (aligned_heap($alignment:literal), u64_state; $($pairs:tt)+) => {
        $crate::export!(@heap_u64_state (aligned_heap $alignment); $($pairs)+);
    };
    (heap, u64_state; $($pairs:tt)+) => {
        $crate::export!(@heap_u64_state heap; $($pairs)+);
    };
    (@heap_u64_state $policy:tt; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            $crate::export!(@heap $policy, $interface, $implementation),
            <$interface as $crate::__private::U64StateExport<$implementation>>::EXPORT
        ),+);
    };
    (payload_returns; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_legacy::<$implementation>(), <$interface>::export_payloads::<$implementation>(),
            <$interface>::export_string_payloads::<$implementation>()
        ),+);
    };
    (borrowed_text, word_record_requests; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_legacy::<$implementation>(),
            <$interface>::export_scalar::<$implementation>(),
            <$interface>::export_text::<$implementation>(),
            <$interface>::export_records::<$implementation>(),
            <$interface>::export_single_record::<$implementation>(),
            <$interface>::export_word_records::<$implementation>()
        ),+);
    };
    (word_record_requests; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_legacy::<$implementation>(),
            <$interface>::export_scalar::<$implementation>(),
            <$interface>::export_records::<$implementation>(),
            <$interface>::export_single_record::<$implementation>(),
            <$interface>::export_word_records::<$implementation>()
        ),+);
    };
    (borrowed_text, single_record_view; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_legacy::<$implementation>(),
            <$interface>::export_scalar::<$implementation>(),
            <$interface>::export_text::<$implementation>(),
            <$interface>::export_records::<$implementation>(),
            <$interface>::export_single_record::<$implementation>()
        ),+);
    };
    (single_record_view; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_legacy::<$implementation>(),
            <$interface>::export_scalar::<$implementation>(),
            <$interface>::export_records::<$implementation>(),
            <$interface>::export_single_record::<$implementation>()
        ),+);
    };
    (borrowed_text, record_slices; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_legacy::<$implementation>(),
            <$interface>::export_scalar::<$implementation>(),
            <$interface>::export_text::<$implementation>(),
            <$interface>::export_records::<$implementation>()
        ),+);
    };
    (record_slices; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_legacy::<$implementation>(),
            <$interface>::export_scalar::<$implementation>(),
            <$interface>::export_records::<$implementation>()
        ),+);
    };
    (text_method_entries; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_legacy::<$implementation>(),
            <$interface>::export_scalar::<$implementation>(),
            <$interface>::export_text::<$implementation>(),
            <$interface>::export_text_methods::<$implementation>()
        ),+);
    };
    (borrowed_text; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_legacy::<$implementation>(),
            <$interface>::export_scalar::<$implementation>(),
            <$interface>::export_text::<$implementation>()
        ),+);
    };
    (scalar_returns; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_legacy::<$implementation>(),
            <$interface>::export_scalar::<$implementation>()
        ),+);
    };
    (buffered, packed, $heap:ident($($args:tt)+), transient; $($pairs:tt)+) => {
        $crate::export!(buffered, packed, ($heap $($args)+), transient; $($pairs)+);
    };
    (buffered, packed, $heap:tt, transient; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_buffered::<$implementation>(),
            <$interface>::export_packed::<$implementation>(),
            $crate::export!(@heap $heap, $interface, $implementation),
            <$interface>::export_transient::<$implementation>()
        ),+);
    };
    (fold; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface as $crate::__private::FoldExport<$implementation>>::EXPORT
        ),+);
    };
    (batch, fold; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface as $crate::__private::BatchExport<$implementation>>::EXPORT,
            <$interface as $crate::__private::FoldExport<$implementation>>::EXPORT
        ),+);
    };
    (batch; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface as $crate::__private::BatchExport<$implementation>>::EXPORT
        ),+);
    };
    (buffered; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_buffered::<$implementation>()
        ),+);
    };
    (packed, $heap:ident($($args:tt)+), transient; $($pairs:tt)+) => {
        $crate::export!(packed, ($heap $($args)+), transient; $($pairs)+);
    };
    (packed, $heap:tt, transient; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_packed::<$implementation>(),
            $crate::export!(@heap $heap, $interface, $implementation),
            <$interface>::export_transient::<$implementation>()
        ),+);
    };
    (packed; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_packed::<$implementation>()
        ),+);
    };
    ($heap:ident($($args:tt)+), transient; $($pairs:tt)+) => {
        $crate::export!(($heap $($args)+), transient; $($pairs)+);
    };
    ($heap:tt, transient; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            $crate::export!(@heap $heap, $interface, $implementation),
            <$interface>::export_transient::<$implementation>()
        ),+);
    };
    (cached_overflow($limit:expr); $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $($crate::export!(@cached OverflowExport, export, $limit, $interface, $implementation)),+);
    };
    ($heap:ident($($args:tt)+); $($pairs:tt)+) => {
        $crate::export!(@with_heap ($heap $($args)+); $($pairs)+);
    };
    (@with_heap $heap:tt; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            $crate::export!(@heap $heap, $interface, $implementation)
        ),+);
    };
    (@cached $form:ident, $default:ident, $limit:expr, $interface:ty, $implementation:ty) => {{
        extern crate std as __traitport_std;
        mod __traitport_cache_policy { pub struct Storage; }
        __traitport_std::thread_local! {
            static __TRAITPORT_FREE: __traitport_std::cell::Cell<::core::option::Option<$crate::__private::Vacant<$implementation>>> =
                const { __traitport_std::cell::Cell::new(::core::option::Option::None) };
        }
        unsafe impl $crate::__private::HeapStorage<$implementation> for __traitport_cache_policy::Storage {
            fn store(value: $implementation) -> *mut $implementation {
                let vacant = __traitport_std::thread::LocalKey::try_with(&__TRAITPORT_FREE, __traitport_std::cell::Cell::take);
                $crate::__private::Vacant::initialize(vacant.ok().flatten(), value)
            }
            unsafe fn destroy(object: *mut $implementation) {
                // Business destruction and deallocation of a displaced box both run outside TLS access.
                let vacant = unsafe { $crate::__private::Vacant::retire(object) };
                let _ = __traitport_std::thread::LocalKey::try_with(&__TRAITPORT_FREE, |slot|
                    __traitport_std::cell::Cell::replace(slot, ::core::option::Option::Some(vacant)));
            }
        }
        if ::core::mem::size_of::<$implementation>() > 0 && ::core::mem::size_of::<$implementation>() <= ($limit) {
            <$interface as $crate::__private::$form<$implementation, __traitport_cache_policy::Storage>>::EXPORT
        } else {
            <$interface>::$default::<$implementation>()
        }
    }};
    (pooled_heap; $($pairs:tt)+) => {
        $crate::export!(@with_heap pooled_heap; $($pairs)+);
    };
    (heap; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_heap::<$implementation>()
        ),+);
    };
    (transient; $($interface:ty => $implementation:ty),+ $(,)?) => {
        $crate::export!(@entries $(
            <$interface>::export::<$implementation>(),
            <$interface>::export_transient::<$implementation>()
        ),+);
    };
    ($($interface:ty => $implementation:ty),+ $(,)?) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn traitport_root_v1() -> $crate::__private::Root {
            const COUNT: usize = 0 $(+ <$interface>::exports::<$implementation>().len())+;
            static EXPORTS: [$crate::__private::Export; COUNT] =
                $crate::__private::Export::flatten(&[$(<$interface>::exports::<$implementation>()),+]);
            $crate::__private::Root::new(&EXPORTS)
        }
    };
    (@heap (aligned_heap $alignment:literal), $interface:ty, $implementation:ty) => {{
        mod __traitport_aligned_heap {
            use $crate::__private::{Boxed, HeapStorage};

            #[repr(C, align($alignment))]
            struct Allocation<T>(T);
            pub(super) struct Storage;

            unsafe impl<T> HeapStorage<T> for Storage {
                fn store(value: T) -> *mut T {
                    Boxed::store(Allocation(value)).cast()
                }
                unsafe fn destroy(object: *mut T) {
                    // The first field is at offset zero. Recover the original box layout for drop.
                    unsafe { Boxed::destroy(object.cast::<Allocation<T>>()) }
                }
            }
        }
        <$interface as $crate::__private::HeapExport<$implementation, __traitport_aligned_heap::Storage>>::EXPORT
    }};
    (@heap (cached_heap $limit:expr), $interface:ty, $implementation:ty) => {
        $crate::export!(@cached HeapExport, export_heap, $limit, $interface, $implementation)
    };
    (@heap heap, $interface:ty, $implementation:ty) => {
        <$interface>::export_heap::<$implementation>()
    };
    (@heap pooled_heap, $interface:ty, $implementation:ty) => {
        $crate::export!(@pool external, $interface, $implementation)
    };
    (@heap (pooled_heap intrusive), $interface:ty, $implementation:ty) => {
        $crate::export!(@pool intrusive, $interface, $implementation)
    };
    (@pool_type external, $implementation:ty) => { $crate::__private::HeapPool<$implementation> };
    (@pool_type intrusive, $implementation:ty) => { $crate::__private::IntrusiveHeapPool<$implementation> };
    (@pool $policy:ident, $interface:ty, $implementation:ty) => {{
        extern crate std as __traitport_provider_std;
        mod __traitport_heap_policy { pub struct Storage; }
        static __TRAITPORT_HEAP_POOL: __traitport_provider_std::sync::Mutex<$crate::export!(@pool_type $policy, $implementation)> =
            __traitport_provider_std::sync::Mutex::new(<$crate::export!(@pool_type $policy, $implementation)>::new());
        // Each concrete export pairs both operations with this one provider-local pool.
        unsafe impl $crate::__private::HeapStorage<$implementation> for __traitport_heap_policy::Storage {
            fn store(value: $implementation) -> *mut $implementation {
                let mut pool = __traitport_provider_std::sync::Mutex::lock(&__TRAITPORT_HEAP_POOL).unwrap();
                <$crate::export!(@pool_type $policy, $implementation)>::store(&mut *pool, value)
            }
            unsafe fn destroy(object: *mut $implementation) {
                // A business destructor can call back into this provider.
                unsafe { __traitport_provider_std::ptr::drop_in_place(object) };
                let mut pool = __traitport_provider_std::sync::Mutex::lock(&__TRAITPORT_HEAP_POOL).unwrap();
                unsafe { <$crate::export!(@pool_type $policy, $implementation)>::release(&mut *pool, object) };
            }
        }
        <$interface as $crate::__private::HeapExport<$implementation, __traitport_heap_policy::Storage>>::EXPORT
    }};
    (@entries $($entry:expr),+) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn traitport_root_v1() -> $crate::__private::Root {
            static EXPORTS: &[$crate::__private::Export] = &[$($entry),+];
            $crate::__private::Root::new(EXPORTS)
        }
    };
}
