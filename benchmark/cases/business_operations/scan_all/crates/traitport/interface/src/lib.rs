#[traitport::interface(id = "org.traitport.business.scan_all", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn scan(&self, seed: u64, visitor: traitport::ByteVisitor<'_>) -> usize;
}
