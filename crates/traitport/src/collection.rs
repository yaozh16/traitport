//! Collection management remains accessible when business methods use the same names.
pub(crate) mod method;

/// Common ownership operations for generated buffered and tagged collections.
/// Use fully qualified trait calls when an interface defines a matching method name.
pub trait ObjectStore: Sized {
    type Object;
    fn with_capacity(capacity: usize) -> Self;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Return the original owner when the collection cannot represent another origin.
    fn try_push(&mut self, object: Self::Object) -> Result<usize, Self::Object>;
}
