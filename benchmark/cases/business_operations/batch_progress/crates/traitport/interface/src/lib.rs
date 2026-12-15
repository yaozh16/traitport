#[traitport::interface(id = "org.traitport.business.batch_progress", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn complete(&self, id: u64) -> bool;
}
