//! Optional word-sized result transport for value interfaces.
use super::super::{AbiValue, ValueTable};
use alloc::vec::Vec;

/// One bit per Option or Result, outermost first in the low bit.
/// The selected scalar keeps its canonical word. Rust enum layouts stay local.
#[doc(hidden)]
#[repr(C)]
pub struct InlineReply {
    tags: u64,
    word: u64,
}

/// Local codec metadata. Only the two words above cross the C boundary.
#[doc(hidden)]
pub struct InlineCodec<T> {
    depth: u32,
    describe: fn(&mut alloc::string::String),
    encode: fn(&T) -> InlineReply,
    decode: fn(InlineReply) -> T,
}

impl<T: AbiValue> InlineCodec<T> {
    pub(crate) const fn scalar() -> Option<Self> {
        match T::SCALAR_RETURN {
            Some((0..=8, _)) => Some(Self {
                depth: 0,
                describe: |out| out.push((b'0' + T::SCALAR_RETURN.unwrap().0 as u8) as char),
                encode: |value| InlineReply {
                    tags: 0,
                    word: encode_scalar(value),
                },
                decode: |reply| {
                    let width = T::SCALAR_RETURN.unwrap().0;
                    T::decode(&mut &reply.word.to_le_bytes()[..width])
                },
            }),
            _ => None,
        }
    }

    pub(crate) const fn optional() -> Option<InlineCodec<Option<T>>> {
        match T::INLINE_RETURN {
            Some(inner) if inner.depth < u64::BITS => Some(InlineCodec {
                depth: inner.depth + 1,
                describe: |out| {
                    out.push('O');
                    (T::INLINE_RETURN.unwrap().describe)(out);
                },
                encode: |value| match value {
                    None => InlineReply { tags: 0, word: 0 },
                    Some(value) => InlineReply::encode(value).wrap(true),
                },
                decode: |reply| (reply.tags & 1 != 0).then(|| reply.inner().decode()),
            }),
            _ => None,
        }
    }

    pub(crate) const fn result<E: AbiValue>() -> Option<InlineCodec<Result<T, E>>> {
        match (T::INLINE_RETURN, E::INLINE_RETURN) {
            (Some(ok), Some(err)) if ok.depth < u64::BITS && err.depth < u64::BITS => {
                Some(InlineCodec {
                    depth: 1 + if ok.depth > err.depth {
                        ok.depth
                    } else {
                        err.depth
                    },
                    describe: |out| {
                        out.push('R');
                        (T::INLINE_RETURN.unwrap().describe)(out);
                        (E::INLINE_RETURN.unwrap().describe)(out);
                    },
                    encode: |value| match value {
                        Ok(value) => InlineReply::encode(value).wrap(true),
                        Err(error) => InlineReply::encode(error).wrap(false),
                    },
                    // Keep the scalar error path short. For one nested Option
                    // or Result, pass a constant tag to its codec so the host
                    // can decode the selected payload without an intermediate enum.
                    decode: if ok.depth == 1 && err.depth == 0 {
                        |reply| {
                            let word = reply.word;
                            if reply.tags & 1 == 0 {
                                Err(reply.inner().decode())
                            } else if reply.tags & 2 == 0 {
                                Ok(InlineReply { tags: 0, word }.decode())
                            } else {
                                Ok(InlineReply { tags: 1, word }.decode())
                            }
                        }
                    } else {
                        |reply| {
                            if reply.tags & 1 != 0 {
                                Ok(reply.inner().decode())
                            } else {
                                Err(reply.inner().decode())
                            }
                        }
                    },
                })
            }
            _ => None,
        }
    }
}

impl InlineReply {
    // Prefix notation also distinguishes custom scalar codecs that share a
    // canonical descriptor with a tagged value but split the words differently.
    pub fn describe<T: AbiValue>(out: &mut alloc::string::String) {
        out.push_str("tagged-word-v1:");
        (T::INLINE_RETURN.unwrap().describe)(out);
        out.push(';');
    }

    #[inline]
    fn wrap(self, tag: bool) -> Self {
        Self {
            tags: (self.tags << 1) | u64::from(tag),
            word: self.word,
        }
    }

    #[inline]
    fn inner(self) -> Self {
        Self {
            tags: self.tags >> 1,
            word: self.word,
        }
    }

    #[inline]
    pub fn encode<T: AbiValue>(value: &T) -> Self {
        (T::INLINE_RETURN.unwrap().encode)(value)
    }

    #[inline]
    pub fn decode<T: AbiValue>(self) -> T {
        (T::INLINE_RETURN.unwrap().decode)(self)
    }
}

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
