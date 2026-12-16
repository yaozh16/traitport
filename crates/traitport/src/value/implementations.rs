//! Recursive encodings for primitive and standard owned Rust values.
use super::{take, AbiValue, AbiValueView, NativeType};
use alloc::{format, string::String, vec::Vec};

macro_rules! numbers {
    ($($ty:ty),*) => {$ (
        impl AbiValue for $ty {
            const NATIVE: Option<NativeType<Self>> = Some(unsafe { NativeType::new(||
                format!("primitive-v1:{}:{}:{}", stringify!($ty), size_of::<Self>(), align_of::<Self>())) });
            const INDEPENDENT_ENCODING: bool = true;
            const FIXED_ARGUMENT: Option<(usize, fn(&Self, &mut [u8]))> =
                Some((core::mem::size_of::<Self>(), |value, out| out.copy_from_slice(&value.to_le_bytes())));
            const SCALAR_RETURN: Option<(usize, fn(&Self) -> u64)> =
                if core::mem::size_of::<Self>() <= 8 {
                    Some((core::mem::size_of::<Self>(), |value| {
                        let bytes = value.to_le_bytes();
                        let mut word = [0; 8];
                        word[..bytes.len()].copy_from_slice(&bytes);
                        u64::from_le_bytes(word)
                    }))
                } else {
                    None
                };
            fn descriptor() -> String { String::from(stringify!($ty)) }
            fn encode(&self, out: &mut Vec<u8>) { out.extend_from_slice(&self.to_le_bytes()); }
            #[inline]
            fn encode_slice(values: &[Self], output: &mut Vec<u8>) {
                if cfg!(target_endian = "little") || core::mem::size_of::<Self>() == 1 {
                    // Only fixed-width integer and float primitives expand this macro.
                    // All their bytes are initialized, with no padding between elements.
                    let bytes = unsafe { core::slice::from_raw_parts(
                        values.as_ptr().cast::<u8>(), core::mem::size_of_val(values),
                    ) };
                    output.extend_from_slice(bytes);
                } else {
                    for value in values { value.encode(output); }
                }
            }
            #[inline]
            fn decode(input: &mut &[u8]) -> Self {
                Self::from_le_bytes(take(input, core::mem::size_of::<Self>()).try_into().unwrap())
            }
            #[inline]
            fn decode_vec(input: &mut &[u8], count: usize) -> Vec<Self> {
                // Validate the contiguous primitive frame once, then decode each word.
                let bytes = take(input, count.checked_mul(core::mem::size_of::<Self>()).unwrap());
                bytes.chunks_exact(core::mem::size_of::<Self>())
                    .map(|chunk| Self::from_le_bytes(chunk.try_into().unwrap())).collect()
            }
        }
    )*};
}
numbers!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, f32, f64);
macro_rules! native_numbers {
    ($($ty:ty => $wire:ty),*) => {$ (
        impl AbiValue for $ty {
            const NATIVE: Option<NativeType<Self>> = Some(unsafe { NativeType::new(||
                format!("primitive-v1:{}:{}:{}", stringify!($ty), size_of::<Self>(), align_of::<Self>())) });
            const INDEPENDENT_ENCODING: bool = true;
            const FIXED_ARGUMENT: Option<(usize, fn(&Self, &mut [u8]))> =
                Some((8, |value, out| out.copy_from_slice(&(*value as $wire).to_le_bytes())));
            const SCALAR_RETURN: Option<(usize, fn(&Self) -> u64)> =
                Some((8, |value| *value as u64));
            fn descriptor() -> String { String::from(stringify!($ty)) }
            fn encode(&self, out: &mut Vec<u8>) { (*self as $wire).encode(out); }
            fn decode(input: &mut &[u8]) -> Self { <$wire>::decode(input).try_into().unwrap() }
        }
    )*};
}
native_numbers!(usize => u64, isize => i64);
impl AbiValue for bool {
    const NATIVE: Option<NativeType<Self>> = Some(unsafe {
        NativeType::new(|| {
            format!(
                "primitive-v1:{}:{}:{}",
                Self::descriptor(),
                size_of::<Self>(),
                align_of::<Self>()
            )
        })
    });
    const INDEPENDENT_ENCODING: bool = true;
    const FIXED_ARGUMENT: Option<(usize, fn(&Self, &mut [u8]))> =
        Some((1, |value, out| out[0] = u8::from(*value)));
    const SCALAR_RETURN: Option<(usize, fn(&Self) -> u64)> = Some((1, |value| u64::from(*value)));
    fn descriptor() -> String {
        String::from("bool")
    }
    fn encode(&self, out: &mut Vec<u8>) {
        (*self as u8).encode(out);
    }
    fn decode(input: &mut &[u8]) -> Self {
        match u8::decode(input) {
            0 => false,
            1 => true,
            _ => panic!("invalid bool"),
        }
    }
}
impl AbiValue for () {
    const NATIVE: Option<NativeType<Self>> = Some(unsafe {
        NativeType::new(|| {
            format!(
                "primitive-v1:{}:{}:{}",
                Self::descriptor(),
                size_of::<Self>(),
                align_of::<Self>()
            )
        })
    });
    const INDEPENDENT_ENCODING: bool = true;
    const FIXED_ARGUMENT: Option<(usize, fn(&Self, &mut [u8]))> = Some((0, |_, _| {}));
    const SCALAR_RETURN: Option<(usize, fn(&Self) -> u64)> = Some((0, |_| 0));
    fn descriptor() -> String {
        String::from("()")
    }
    fn encode(&self, _: &mut Vec<u8>) {}
    fn decode(_: &mut &[u8]) -> Self {}
}
impl<T: AbiValue> AbiValue for Vec<T> {
    fn reply_size(&self) -> Option<usize> {
        if let Some(width) = super::argument_width::<T>() {
            return self.len().checked_mul(width)?.checked_add(size_of::<u64>());
        }
        // Size nested owned fields before allocating a fresh frame.
        self.iter().try_fold(size_of::<u64>(), |size, value| {
            size.checked_add(value.reply_size()?)
        })
    }
    const INDEPENDENT_ENCODING: bool = T::INDEPENDENT_ENCODING;
    fn descriptor() -> String {
        format!("Vec<{}>", T::descriptor())
    }
    fn encode(&self, out: &mut Vec<u8>) {
        (self.len() as u64).encode(out);
        T::encode_slice(self, out);
    }
    fn decode(input: &mut &[u8]) -> Self {
        let count = usize::try_from(u64::decode(input)).unwrap();
        T::decode_vec(input, count)
    }
}
impl AbiValue for String {
    fn reply_size(&self) -> Option<usize> {
        self.len().checked_add(size_of::<u64>())
    }
    const INDEPENDENT_ENCODING: bool = true;
    fn descriptor() -> String {
        String::from("String:utf8")
    }
    fn encode(&self, out: &mut Vec<u8>) {
        (self.len() as u64).encode(out);
        out.extend_from_slice(self.as_bytes());
    }
    fn decode(input: &mut &[u8]) -> Self {
        let count = usize::try_from(u64::decode(input)).unwrap();
        String::from_utf8(take(input, count).into()).unwrap()
    }
}
impl AbiValueView for Vec<u8> {
    type View = [u8];
    const PAYLOAD: Option<super::PayloadCodec<Self>> = Some(super::PayloadCodec {
        kind: super::PayloadKind::Bytes,
        into_bytes: |value| value,
        view: |bytes| bytes,
    });
    #[inline]
    fn decode_view<'a>(input: &mut &'a [u8]) -> &'a [u8] {
        let len = usize::try_from(u64::decode(input)).unwrap();
        take(input, len)
    }
}

impl AbiValueView for String {
    type View = str;
    const STRING_PAYLOAD: Option<super::StringPayloadCodec<Self>> =
        Some(super::StringPayloadCodec {
            into_string: |value| value,
            view: |text| text,
        });
    const PAYLOAD: Option<super::PayloadCodec<Self>> = Some(super::PayloadCodec {
        kind: super::PayloadKind::Utf8,
        into_bytes: String::into_bytes,
        view: |bytes| core::str::from_utf8(bytes).unwrap(),
    });
    #[inline]
    fn decode_view<'a>(input: &mut &'a [u8]) -> &'a str {
        super::decode_str(input)
    }
}

impl<T: AbiValue> AbiValue for Option<T> {
    const INLINE_RETURN: Option<super::InlineCodec<Self>> = super::InlineCodec::<T>::optional();
    const INDEPENDENT_ENCODING: bool = T::INDEPENDENT_ENCODING;
    fn descriptor() -> String {
        format!("Option<{}>", T::descriptor())
    }
    fn encode(&self, out: &mut Vec<u8>) {
        self.is_some().encode(out);
        if let Some(value) = self {
            value.encode(out);
        }
    }
    fn decode(input: &mut &[u8]) -> Self {
        bool::decode(input).then(|| T::decode(input))
    }
}
impl<T: AbiValue, E: AbiValue> AbiValue for Result<T, E> {
    const INLINE_RETURN: Option<super::InlineCodec<Self>> = super::InlineCodec::<T>::result::<E>();
    const INDEPENDENT_ENCODING: bool = T::INDEPENDENT_ENCODING && E::INDEPENDENT_ENCODING;
    fn descriptor() -> String {
        format!("Result<{},{}>", T::descriptor(), E::descriptor())
    }
    fn encode(&self, out: &mut Vec<u8>) {
        self.is_ok().encode(out);
        match self {
            Ok(value) => value.encode(out),
            Err(error) => error.encode(out),
        }
    }
    fn decode(input: &mut &[u8]) -> Self {
        if bool::decode(input) {
            Ok(T::decode(input))
        } else {
            Err(E::decode(input))
        }
    }
}
impl<T: AbiValue, const N: usize> AbiValue for [T; N] {
    const NATIVE: Option<NativeType<Self>> = if T::NATIVE.is_some() {
        Some(unsafe {
            NativeType::new(|| {
                let element = T::NATIVE.unwrap().descriptor();
                format!(
                    "array-v1:{}:{}:{}:{}:{}",
                    N,
                    size_of::<Self>(),
                    align_of::<Self>(),
                    element.len(),
                    element
                )
            })
        })
    } else {
        None
    };
    const INDEPENDENT_ENCODING: bool = T::INDEPENDENT_ENCODING;
    fn descriptor() -> String {
        format!("[{};{}]", T::descriptor(), N)
    }
    fn encode(&self, out: &mut Vec<u8>) {
        T::encode_slice(self, out);
    }
    fn decode(input: &mut &[u8]) -> Self {
        core::array::from_fn(|_| T::decode(input))
    }
}
