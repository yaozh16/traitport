//! Sealed reversible indices for a collection's private dispatch registry.
mod sealed {
    pub trait Sealed {}
    impl Sealed for u8 {}
    impl Sealed for u16 {}
    impl Sealed for usize {}
}
/// Storage width for dispatch IDs. Only u8, u16 and usize are supported.
/// Sealing ensures that decoding an encoded index always returns the original.
pub trait DispatchIndex: sealed::Sealed + Copy {
    fn encode(index: usize) -> Option<Self>;
    fn decode(self) -> usize;
}
macro_rules! index {
    ($($ty:ty),*) => {$ (
        impl DispatchIndex for $ty {
            fn encode(index: usize) -> Option<Self> { Self::try_from(index).ok() }
            fn decode(self) -> usize { self as usize }
        }
    )*};
}
index!(u8, u16, usize);
