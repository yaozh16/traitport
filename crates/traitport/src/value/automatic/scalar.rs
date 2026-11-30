//! Optional word-sized result transport for value interfaces.
use super::super::{AbiValue, ValueTable};
use alloc::vec::Vec;

/// Returns up to eight canonical little-endian bytes in the low bits.
pub type ScalarCall = unsafe extern "C" fn(*mut (), usize, crate::__private::Slice<'_, u8>) -> u64;

#[doc(hidden)]
#[repr(C)]
pub struct ScalarTable {
    pub base: ValueTable,
    pub call_scalar: ScalarCall,
}

/// A compatible custom codec may describe the same bytes as a built-in scalar.
pub fn encode_scalar<T: AbiValue>(value: &T) -> u64 {
    if let Some((_, encode)) = T::SCALAR_RETURN {
        return encode(value);
    }
    let mut encoded = Vec::new();
    value.encode(&mut encoded);
    let mut word = [0; 8];
    word[..encoded.len()].copy_from_slice(&encoded);
    u64::from_le_bytes(word)
}
