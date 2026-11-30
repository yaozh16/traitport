//! Pass a small canonical request alongside a verified record view.
use super::{argument_width, AbiValue, CallBuffer, RecordView, SingleRecordTable};
use crate::abi::Slice;

pub const fn word_request_width<T: AbiValue>() -> u8 {
    match argument_width::<T>() {
        Some(n) if n <= core::mem::size_of::<u64>() => n as u8,
        _ => 0,
    }
}

type WordRecordCall<R> = unsafe extern "C" fn(*mut (), usize, u64, RecordView<'_>) -> R;

#[repr(C)]
pub struct WordRecordCalls {
    pub call: WordRecordCall<CallBuffer>,
    pub call_scalar: WordRecordCall<u64>,
}

#[repr(C)]
pub struct WordRecordTable<Base> {
    pub base: SingleRecordTable<Base>,
    pub widths: extern "C" fn() -> Slice<'static, u8>,
    pub calls: WordRecordCalls,
}

/// Each selected method uses the factory and callbacks from the same export.
pub struct WordRecordBinding<'lib, B, const N: usize> {
    base: B,
    methods: [Option<&'lib WordRecordCalls>; N],
}

impl<'lib, B, const N: usize> WordRecordBinding<'lib, B, N> {
    /// # Safety
    /// The provider must own the base factory and match its checked interface
    /// and record layout. Widths describe that provider's methods in trait order.
    pub unsafe fn new(
        base: B,
        widths: &[u8; N],
        provider: Option<(&'lib WordRecordCalls, &[u8])>,
    ) -> Self {
        let provider = provider.filter(|(_, actual)| actual.len() == N);
        let methods = core::array::from_fn(|i| {
            let (calls, actual) = provider?;
            (widths[i] != 0 && widths[i] == actual[i]).then_some(calls)
        });
        Self { base, methods }
    }

    pub fn method(&self, index: usize) -> Option<&'lib WordRecordCalls> {
        self.methods[index]
    }

    pub fn base(&self) -> &B {
        &self.base
    }

    /// # Safety
    /// Only forward a trait call. Keep the base and its transport state paired.
    pub unsafe fn base_mut(&mut self) -> &mut B {
        &mut self.base
    }

    /// # Safety
    /// The object must come from this binding's base factory.
    pub unsafe fn for_object<T>(&self, base: T) -> WordRecordBinding<'lib, T, N> {
        WordRecordBinding {
            base,
            methods: self.methods,
        }
    }
}
