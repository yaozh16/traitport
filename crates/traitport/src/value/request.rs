//! Encode shared slices and fill fixed-width requests in the caller's stack frame.
use super::{decode_str, native_field, AbiValue, Utf8View};
use alloc::{string::String, vec::Vec};

pub const fn argument_width<T: AbiValue>() -> Option<usize> {
    match T::FIXED_ARGUMENT {
        Some((width, _)) => Some(width),
        None => None,
    }
}

pub const fn request_stack_size(widths: &[Option<usize>]) -> Option<usize> {
    // Bound the frame of each nested call. The proxy reserves only the actual
    // wire size, including zero for a method with only zero-width arguments.
    const MAX_STACK_BYTES: usize = 256;
    let mut total = 0;
    let mut index = 0;
    while index < widths.len() {
        match widths[index] {
            Some(width) if width <= MAX_STACK_BYTES - total => total += width,
            _ => return None,
        }
        index += 1;
    }
    Some(total)
}

#[inline]
pub fn write_argument<'a, T: AbiValue>(value: &T, output: &'a mut [u8]) -> &'a mut [u8] {
    // The generated proxy checks every argument's width before choosing storage.
    let (width, write) = T::FIXED_ARGUMENT.unwrap();
    let (argument, rest) = output.split_at_mut(width);
    write(value, argument);
    rest
}

mod sealed {
    pub trait Sealed {}
    impl<T: super::AbiValue> Sealed for T {}
    impl Sealed for super::Utf8View<'_> {}
}

/// Shared slice arguments may borrow from the request during fallback decoding.
/// Only these implementations can authorize a native slice representation.
#[doc(hidden)]
pub trait SliceElement: sealed::Sealed + Sized {
    type Codec: AbiValue;
    type Decoded<'a>;
    const NATIVE: bool;
    fn describe(schema: &mut String) -> Option<()>;
    fn encode_slice(values: &[Self], output: &mut Vec<u8>);
    fn decode_slice<'a>(input: &mut &'a [u8]) -> Vec<Self::Decoded<'a>>;
}

impl<T: AbiValue> SliceElement for T {
    type Codec = Vec<T>;
    type Decoded<'a> = T;
    const NATIVE: bool = T::NATIVE.is_some();

    fn describe(schema: &mut String) -> Option<()> {
        schema.push_str("slice-value-v1:");
        native_field::<T>(schema)
    }

    fn encode_slice(values: &[T], output: &mut Vec<u8>) {
        (values.len() as u64).encode(output);
        <T as AbiValue>::encode_slice(values, output);
    }

    fn decode_slice<'a>(input: &mut &'a [u8]) -> Vec<T> {
        <Vec<T> as AbiValue>::decode(input)
    }
}

impl SliceElement for Utf8View<'_> {
    // Share the canonical text encoding with owned strings. The native
    // descriptor must distinguish borrowed pointer-length pairs from owners.
    type Codec = Vec<String>;
    type Decoded<'a> = Utf8View<'a>;
    const NATIVE: bool = true;

    fn describe(schema: &mut String) -> Option<()> {
        schema.push_str("utf8-slice-v1;");
        Some(())
    }

    fn encode_slice(values: &[Self], output: &mut Vec<u8>) {
        (values.len() as u64).encode(output);
        for text in values {
            (text.as_bytes().len() as u64).encode(output);
            output.extend_from_slice(text.as_bytes());
        }
    }

    fn decode_slice<'a>(input: &mut &'a [u8]) -> Vec<Utf8View<'a>> {
        let count = u64::decode(input);
        (0..count)
            .map(|_| Utf8View::new(decode_str(input)))
            .collect()
    }
}
