#[traitport::interface(id = "org.traitport.business.worker_reply", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn request(&self, id: u64) -> u64;
}
