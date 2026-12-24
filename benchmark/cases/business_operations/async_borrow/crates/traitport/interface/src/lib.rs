//! One native poll entry with borrowed inputs and a caller-owned continuation.
#[traitport::interface(id = "org.traitport.business.async_borrow", version = 1)]
pub trait Operation {
    fn create() -> Self;

    /// Start with a zero word. A pending poll requests a wake and saves the next
    /// state in that word. A ready poll writes the result in its place.
    fn poll(&self, request: &[u8], context: &[u64; 1], state: &mut [u64]) -> bool;
}
