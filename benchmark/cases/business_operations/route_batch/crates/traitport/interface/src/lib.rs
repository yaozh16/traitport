#[traitport::interface(id = "org.traitport.business.route_batch", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn consume(&self, data: &[u64], indices: &[u32]) -> u64;
}
