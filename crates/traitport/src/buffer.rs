//! Relocatable caller-selected storage for optional buffered interface objects.
pub(crate) mod arena;
mod blocks;
pub(crate) mod pool;
pub(crate) mod strided;

use core::{
    cell::UnsafeCell,
    mem::{align_of, size_of, MaybeUninit},
};

#[repr(C)]
union Slot<const WORDS: usize> {
    words: [MaybeUninit<usize>; WORDS],
    heap: *mut (),
}

/// Smallest capacity parameter that can store a private state inline.
/// Even a zero-capacity slot has room for the origin heap pointer.
#[inline]
pub const fn min_inline_words(size: usize, alignment: usize) -> Option<usize> {
    if alignment > align_of::<Slot<0>>() {
        None
    } else if size <= size_of::<Slot<0>>() {
        Some(0)
    } else {
        Some(size.div_ceil(size_of::<usize>()))
    }
}

#[doc(hidden)]
#[inline]
pub fn select_capacity(
    capacities: &[usize],
    requirements: impl Iterator<Item = Option<usize>>,
) -> Option<usize> {
    let ceiling = capacities.iter().copied().max()?;
    // Origins that would use the heap at the ceiling impose no row-width requirement.
    let needed = requirements
        .flatten()
        .filter(|&n| n <= ceiling)
        .max()
        .unwrap_or(0);
    capacities.iter().copied().filter(|&n| n >= needed).min()
}

/// Run an expression with the smallest offered capacity that keeps every eligible
/// origin inline. Pass a slice or array of generated buffered layouts, a nonempty
/// list of concrete constant capacities in words, and a name for the selected constant.
/// The choice runs once and the body can use that constant as a type argument.
#[macro_export]
macro_rules! with_buffer_capacity {
    ($layouts:expr, [$($capacity:expr),+ $(,)?], |$words:ident| $body:expr $(,)?) => {{
        let choice = $crate::__private::select_capacity(
            &[$($capacity),+], ($layouts).iter().map(|layout| layout.inline_words()),
        );
        match choice {
            $(::core::option::Option::Some(value) if value == $capacity => {
                // Resolve the offer outside the block that names the selected width.
                enum __TraitPortBufferOffer {}
                impl __TraitPortBufferOffer { const WORDS: usize = $capacity; }
                { const $words: usize = __TraitPortBufferOffer::WORDS; $body }
            },)+
            _ => ::core::unreachable!("a nonempty capacity list always covers its selected width"),
        }
    }};
}

/// The provider interprets these bytes; UnsafeCell permits interior mutability.
/// The pointer arm reserves at least one word and prevents automatic Send/Sync.
#[repr(transparent)]
pub struct Buffer<const WORDS: usize>(UnsafeCell<Slot<WORDS>>);
impl<const WORDS: usize> Buffer<WORDS> {
    pub fn empty() -> Self {
        Self(UnsafeCell::new(Slot {
            words: [MaybeUninit::uninit(); WORDS],
        }))
    }
    pub const fn fits(size: usize, alignment: usize) -> bool {
        matches!(min_inline_words(size, alignment), Some(required) if required <= WORDS)
    }
    pub fn as_ptr(&self) -> *mut () {
        self.0.get().cast()
    }
}

/// Host-owned storage for successive instances of a verified private layout.
#[doc(hidden)]
pub struct LayoutBuffer {
    address: core::ptr::NonNull<u8>,
    layout: core::alloc::Layout,
}

impl LayoutBuffer {
    pub fn new(size: usize, alignment: usize) -> Self {
        // Reserve at least one byte so zero-sized private states also have an aligned address.
        let layout = core::alloc::Layout::from_size_align(size.max(1), alignment).unwrap();
        Self::try_allocate(layout).unwrap_or_else(|| alloc::alloc::handle_alloc_error(layout))
    }

    fn try_allocate(layout: core::alloc::Layout) -> Option<Self> {
        let address = core::ptr::NonNull::new(unsafe { alloc::alloc::alloc(layout) })?;
        Some(Self { address, layout })
    }

    pub fn as_ptr(&self) -> *mut () {
        self.address.as_ptr().cast()
    }
}

impl Drop for LayoutBuffer {
    fn drop(&mut self) {
        // The scoped object has already been destroyed. Release its original allocation.
        unsafe { alloc::alloc::dealloc(self.address.as_ptr(), self.layout) };
    }
}
