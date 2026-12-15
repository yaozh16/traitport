#[traitport::interface(id = "org.traitport.business.atomic_batch", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn write(&self, values: &[u64], atomic: bool) -> u64;
}
