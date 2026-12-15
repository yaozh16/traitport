#[traitport::interface(id = "org.traitport.business.stream_reset", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn stream(&self, seed: u64, visitor: traitport::ByteVisitor<'_>) -> u64;
}
