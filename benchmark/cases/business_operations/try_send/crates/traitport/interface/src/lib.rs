#[traitport::interface(id = "org.traitport.business.try_send", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn deliver(&self, id: u64) -> u64;
}
