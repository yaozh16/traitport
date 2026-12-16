//! A stable owning vector with local element operations and a process allocation domain.
use super::allocation::Allocation;
use crate::{AbiValue, NativeType};
use alloc::{string::String as RustString, vec::Vec as RustVec};
use core::{
    alloc::Layout,
    fmt,
    iter::FusedIterator,
    mem,
    ops::{Deref, DerefMut},
    ptr, slice,
};

/// An owning vector whose supported elements can move across native interfaces.
///
/// Unix and Windows storage uses the process allocator, independently of the
/// Rust global allocator. Other targets use local allocation and value encoding.
/// Native transfer requires matching element layouts and allocator domains.
#[repr(C)]
pub struct Vec<T> {
    pointer: *mut T,
    len: usize,
    capacity: usize,
}

// The allocation is exclusively owned; sharing follows the element's usual bounds.
unsafe impl<T: Send> Send for Vec<T> {}
unsafe impl<T: Sync> Sync for Vec<T> {}

impl<T> Vec<T> {
    #[inline]
    pub const fn new() -> Self {
        Self {
            pointer: ptr::NonNull::<T>::dangling().as_ptr(),
            len: 0,
            capacity: if mem::size_of::<T>() == 0 {
                usize::MAX
            } else {
                0
            },
        }
    }

    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        let mut result = Self::new();
        if mem::size_of::<T>() != 0 && capacity != 0 {
            result.pointer = Allocation::allocate(Self::layout(capacity)).cast();
            result.capacity = capacity;
        }
        result
    }

    #[inline]
    fn layout(capacity: usize) -> Layout {
        Layout::array::<T>(capacity).expect("stable vector capacity overflow")
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    #[inline]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    #[inline]
    pub fn as_slice(&self) -> &[T] {
        // The first len elements are initialized, including aligned empty/ZST storage.
        unsafe { slice::from_raw_parts(self.pointer, self.len) }
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe { slice::from_raw_parts_mut(self.pointer, self.len) }
    }

    #[inline]
    pub fn reserve(&mut self, additional: usize) {
        let required = self
            .len
            .checked_add(additional)
            .expect("stable vector capacity overflow");
        if required <= self.capacity {
            return;
        }
        let capacity = required.max(self.capacity.saturating_mul(2)).max(4);
        let pointer = Allocation::allocate(Self::layout(capacity)).cast::<T>();
        // Move initialized elements; the old allocation no longer owns these values.
        unsafe {
            ptr::copy_nonoverlapping(self.pointer, pointer, self.len);
            self.release_storage();
        }
        self.pointer = pointer;
        self.capacity = capacity;
    }

    #[inline]
    pub fn push(&mut self, value: T) {
        self.reserve(1);
        unsafe { self.pointer.add(self.len).write(value) };
        self.len += 1;
    }

    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        Some(unsafe { self.pointer.add(self.len).read() })
    }

    #[inline]
    pub fn clear(&mut self) {
        self.truncate(0);
    }

    #[inline]
    pub fn truncate(&mut self, len: usize) {
        if len >= self.len {
            return;
        }
        let removed = self.len - len;
        self.len = len;
        // Shrink ownership first. Slice drop handles remaining elements if one panics.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                self.pointer.add(len),
                removed,
            ))
        };
    }

    #[inline]
    pub fn extend_from_slice(&mut self, values: &[T])
    where
        T: Clone,
    {
        self.reserve(values.len());
        for value in values {
            // Capacity covers the entire slice. Commit each element after cloning
            // so a panicking Clone leaves exactly the initialized prefix owned.
            unsafe { self.pointer.add(self.len).write(value.clone()) };
            self.len += 1;
        }
    }

    /// Deep-copy the elements into a new standard Rust allocation.
    pub fn to_std(&self) -> RustVec<T>
    where
        T: Clone,
    {
        self.as_slice().to_vec()
    }

    /// Move the elements into a new standard Rust allocation.
    pub fn into_std(self) -> RustVec<T> {
        self.into_iter().collect()
    }

    /// Move storage between the vector and the string's heap representation.
    pub(super) fn into_raw_parts(self) -> (*mut T, usize, usize) {
        let value = mem::ManuallyDrop::new(self);
        (value.pointer, value.len, value.capacity)
    }

    /// # Safety
    /// The parts must transfer the sole ownership of a vector from this module.
    pub(super) unsafe fn from_raw_parts(pointer: *mut T, len: usize, capacity: usize) -> Self {
        Self {
            pointer,
            len,
            capacity,
        }
    }

    #[inline]
    unsafe fn release_storage(&mut self) {
        if mem::size_of::<T>() != 0 && self.capacity != 0 {
            unsafe { Allocation::deallocate(self.pointer.cast(), Self::layout(self.capacity)) };
        }
    }
}

impl<T> Drop for Vec<T> {
    #[inline]
    fn drop(&mut self) {
        struct Storage<T>(*mut T, usize);
        impl<T> Drop for Storage<T> {
            fn drop(&mut self) {
                if mem::size_of::<T>() != 0 && self.1 != 0 {
                    unsafe { Allocation::deallocate(self.0.cast(), Vec::<T>::layout(self.1)) };
                }
            }
        }
        // Keep deallocation active even if an element destructor unwinds.
        let _storage = Storage(self.pointer, self.capacity);
        unsafe { ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.pointer, self.len)) };
    }
}

impl<T> Default for Vec<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T> Deref for Vec<T> {
    type Target = [T];
    #[inline]
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T> DerefMut for Vec<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}
impl<T> AsRef<[T]> for Vec<T> {
    fn as_ref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T> AsMut<[T]> for Vec<T> {
    fn as_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}
impl<T: Clone> Clone for Vec<T> {
    fn clone(&self) -> Self {
        let mut result = Self::with_capacity(self.len);
        result.extend_from_slice(self);
        result
    }
}
impl<T: fmt::Debug> fmt::Debug for Vec<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_slice(), formatter)
    }
}
impl<T, U> PartialEq<Vec<U>> for Vec<T>
where
    T: PartialEq<U>,
{
    fn eq(&self, other: &Vec<U>) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl<T, U> PartialEq<[U]> for Vec<T>
where
    T: PartialEq<U>,
{
    fn eq(&self, other: &[U]) -> bool {
        self.as_slice() == other
    }
}
impl<T, U, const N: usize> PartialEq<[U; N]> for Vec<T>
where
    T: PartialEq<U>,
{
    fn eq(&self, other: &[U; N]) -> bool {
        self.as_slice() == other
    }
}
impl<T, U> PartialEq<RustVec<U>> for Vec<T>
where
    T: PartialEq<U>,
{
    fn eq(&self, other: &RustVec<U>) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl<T: Eq> Eq for Vec<T> {}
impl<T> Extend<T> for Vec<T> {
    #[inline]
    fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) {
        let mut values = values.into_iter();
        let count = values.size_hint().0;
        self.reserve(count);
        // Bound writes by the reservation even if the iterator lies. Publish
        // each initialized element before next() can panic or end early.
        for _ in 0..count {
            let Some(value) = values.next() else { return };
            unsafe { self.pointer.add(self.len).write(value) };
            self.len += 1;
        }
        // Extra elements still use checked growth.
        values.for_each(|value| self.push(value));
    }
}
impl<T> FromIterator<T> for Vec<T> {
    #[inline]
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        let values = values.into_iter();
        let mut result = Self::with_capacity(values.size_hint().0);
        result.extend(values);
        result
    }
}
impl<T> From<RustVec<T>> for Vec<T> {
    #[inline]
    fn from(values: RustVec<T>) -> Self {
        values.into_iter().collect()
    }
}
impl<T, const N: usize> From<[T; N]> for Vec<T> {
    #[inline]
    fn from(values: [T; N]) -> Self {
        values.into_iter().collect()
    }
}
impl<T: Clone> From<&[T]> for Vec<T> {
    #[inline]
    fn from(values: &[T]) -> Self {
        values.iter().cloned().collect()
    }
}

/// Consuming iteration keeps the allocation alive until all remaining values drop.
pub struct IntoIter<T> {
    buffer: Vec<T>,
    front: usize,
    back: usize,
}

impl<T> IntoIterator for Vec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;
    fn into_iter(mut self) -> Self::IntoIter {
        let back = self.len;
        self.len = 0;
        IntoIter {
            buffer: self,
            front: 0,
            back,
        }
    }
}
impl<'a, T> IntoIterator for &'a Vec<T> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}
impl<'a, T> IntoIterator for &'a mut Vec<T> {
    type Item = &'a mut T;
    type IntoIter = slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_mut_slice().iter_mut()
    }
}
impl<T> Iterator for IntoIter<T> {
    type Item = T;
    #[inline]
    fn next(&mut self) -> Option<T> {
        if self.front == self.back {
            return None;
        }
        let index = self.front;
        self.front += 1;
        Some(unsafe { self.buffer.pointer.add(index).read() })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.back - self.front;
        (remaining, Some(remaining))
    }
}
impl<T> DoubleEndedIterator for IntoIter<T> {
    #[inline]
    fn next_back(&mut self) -> Option<T> {
        if self.front == self.back {
            return None;
        }
        self.back -= 1;
        Some(unsafe { self.buffer.pointer.add(self.back).read() })
    }
}
impl<T> ExactSizeIterator for IntoIter<T> {}
impl<T> FusedIterator for IntoIter<T> {}
impl<T> Drop for IntoIter<T> {
    #[inline]
    fn drop(&mut self) {
        // The buffer's zero len prevents it from dropping moved elements again.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                self.buffer.pointer.add(self.front),
                self.back - self.front,
            ))
        };
    }
}

impl<T: AbiValue> Vec<T> {
    fn native_descriptor() -> RustString {
        let element = T::NATIVE.expect("native vector element").descriptor();
        alloc::format!(
            "owned-vec@1:{}:{}:{}:{}:{}:{}:{}:{}",
            mem::size_of::<Self>(),
            mem::align_of::<Self>(),
            mem::offset_of!(Self, pointer),
            mem::offset_of!(Self, len),
            mem::offset_of!(Self, capacity),
            Allocation::descriptor(),
            element.len(),
            element,
        )
    }
}

impl<T: AbiValue> AbiValue for Vec<T> {
    const INDEPENDENT_ENCODING: bool = T::INDEPENDENT_ENCODING;
    const NATIVE: Option<NativeType<Self>> = if Allocation::STABLE && T::NATIVE.is_some() {
        // Matching recursive element and allocator descriptors permit ownership transfer.
        Some(unsafe { NativeType::new(Self::native_descriptor) })
    } else {
        None
    };

    fn descriptor() -> RustString {
        alloc::format!("Vec<{}>", T::descriptor())
    }
    fn reply_size(&self) -> Option<usize> {
        if let Some((width, _)) = T::FIXED_ARGUMENT {
            return self
                .len
                .checked_mul(width)?
                .checked_add(mem::size_of::<u64>());
        }
        self.iter().try_fold(mem::size_of::<u64>(), |size, value| {
            size.checked_add(value.reply_size()?)
        })
    }
    fn encode(&self, output: &mut RustVec<u8>) {
        (self.len as u64).encode(output);
        T::encode_slice(self, output);
    }
    fn decode(input: &mut &[u8]) -> Self {
        let count = usize::try_from(u64::decode(input)).unwrap();
        (0..count).map(|_| T::decode(input)).collect()
    }
}

impl crate::AbiValueView for Vec<u8> {
    type View = [u8];
    fn decode_view<'a>(input: &mut &'a [u8]) -> &'a [u8] {
        <RustVec<u8> as crate::AbiValueView>::decode_view(input)
    }
}
