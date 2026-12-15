#[traitport::interface(id = "org.traitport.business.event_dispatch", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn handle(&self, id: u64, fields: u64) -> u64;
}
