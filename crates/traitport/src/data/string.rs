//! UTF-8 strings with inline short text and stable owning heap storage.
mod constants;
mod storage;
use super::Vec;
use crate::{AbiValue, AbiValueView, NativeType};
use alloc::{string::String as RustString, vec::Vec as RustVec};
use core::{
    fmt, mem,
    ops::{Deref, DerefMut},
    str,
};
use storage::Storage;

/// An owned UTF-8 string whose storage may move across matching native interfaces.
///
/// Up to two machine words of text fit inside the three-word string object.
/// Inline bytes move with the object. Longer text uses the process allocation
/// domain, with the same ownership guarantees as [`Vec`].
#[repr(transparent)]
pub struct String {
    bytes: Storage,
}

impl String {
    #[inline]
    pub const fn new() -> Self {
        Self {
            bytes: Storage::new(),
        }
    }
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            bytes: Storage::with_capacity(capacity),
        }
    }
    #[inline]
    pub fn len(&self) -> usize {
        self.bytes.len()
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    #[inline]
    pub fn capacity(&self) -> usize {
        self.bytes.capacity()
    }
    #[inline]
    pub fn reserve(&mut self, additional: usize) {
        self.bytes.reserve(additional);
    }
    #[inline]
    pub fn clear(&mut self) {
        self.bytes.truncate(0);
    }
    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    #[inline]
    pub fn as_str(&self) -> &str {
        // All constructors and mutation methods preserve UTF-8.
        unsafe { str::from_utf8_unchecked(self.bytes.as_slice()) }
    }
    #[inline]
    pub fn as_mut_str(&mut self) -> &mut str {
        unsafe { str::from_utf8_unchecked_mut(self.bytes.as_mut_slice()) }
    }
    #[inline]
    pub fn push_str(&mut self, value: &str) {
        self.bytes.extend_from_slice(value.as_bytes());
    }
    #[inline]
    pub fn push(&mut self, value: char) {
        self.push_str(value.encode_utf8(&mut [0; 4]));
    }
    #[inline]
    pub fn pop(&mut self) -> Option<char> {
        let value = self.chars().next_back()?;
        self.bytes.truncate(self.len() - value.len_utf8());
        Some(value)
    }
    pub fn from_utf8(bytes: Vec<u8>) -> Result<Self, str::Utf8Error> {
        str::from_utf8(&bytes)?;
        Ok(Self {
            bytes: Storage::from_vec(bytes),
        })
    }
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes.into_vec()
    }

    /// Copy the text into a new allocation owned by the current Rust allocator.
    pub fn to_std(&self) -> RustString {
        RustString::from(self.as_str())
    }

    fn native_descriptor() -> RustString {
        let bytes = Storage::descriptor();
        alloc::format!(
            "owned-string:utf8@2:{}:{}:{}:{}:{}",
            mem::size_of::<Self>(),
            mem::align_of::<Self>(),
            mem::offset_of!(Self, bytes),
            bytes.len(),
            bytes
        )
    }
}

impl Default for String {
    fn default() -> Self {
        Self::new()
    }
}
impl Clone for String {
    #[inline]
    fn clone(&self) -> Self {
        Self::from(self.as_str())
    }
}
impl PartialEq for String {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}
impl Eq for String {}

impl Deref for String {
    type Target = str;
    #[inline]
    fn deref(&self) -> &str {
        self.as_str()
    }
}
impl DerefMut for String {
    #[inline]
    fn deref_mut(&mut self) -> &mut str {
        self.as_mut_str()
    }
}
impl AsRef<str> for String {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
impl AsRef<[u8]> for String {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}
impl fmt::Debug for String {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), formatter)
    }
}
impl fmt::Display for String {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}
impl fmt::Write for String {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        self.push_str(value);
        Ok(())
    }
}
impl PartialEq<str> for String {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}
impl PartialEq<&str> for String {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}
impl PartialEq<RustString> for String {
    fn eq(&self, other: &RustString) -> bool {
        self.as_str() == other.as_str()
    }
}
impl From<&str> for String {
    #[inline]
    fn from(value: &str) -> Self {
        let mut result = Self::with_capacity(value.len());
        result.push_str(value);
        result
    }
}
impl From<RustString> for String {
    #[inline]
    fn from(value: RustString) -> Self {
        Self::from(value.as_str())
    }
}
impl From<&RustString> for String {
    #[inline]
    fn from(value: &RustString) -> Self {
        Self::from(value.as_str())
    }
}
impl FromIterator<char> for String {
    #[inline]
    fn from_iter<I: IntoIterator<Item = char>>(values: I) -> Self {
        let mut result = Self::new();
        result.extend(values);
        result
    }
}
impl Extend<char> for String {
    #[inline]
    fn extend<I: IntoIterator<Item = char>>(&mut self, values: I) {
        let values = values.into_iter();
        self.reserve(values.size_hint().0);
        for value in values {
            self.push(value);
        }
    }
}

impl AbiValue for String {
    const INDEPENDENT_ENCODING: bool = true;
    const NATIVE: Option<NativeType<Self>> = if <Vec<u8> as AbiValue>::NATIVE.is_some() {
        // The tagged storage contract is refined by the UTF-8 invariant.
        Some(unsafe { NativeType::new(Self::native_descriptor) })
    } else {
        None
    };
    fn descriptor() -> RustString {
        RustString::from("String:utf8")
    }
    fn reply_size(&self) -> Option<usize> {
        self.len().checked_add(mem::size_of::<u64>())
    }
    fn encode(&self, output: &mut RustVec<u8>) {
        (self.len() as u64).encode(output);
        output.extend_from_slice(self.as_bytes());
    }
    fn decode(input: &mut &[u8]) -> Self {
        Self::from(<RustString as AbiValueView>::decode_view(input))
    }
}
impl AbiValueView for String {
    type View = str;
    fn decode_view<'a>(input: &mut &'a [u8]) -> &'a str {
        <RustString as AbiValueView>::decode_view(input)
    }
}
