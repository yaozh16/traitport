#[traitport::interface(id = "org.traitport.business.transaction_finish", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn begin(&self, id: u64) -> bool;
    fn stage(&self, x: u64);
    fn finish(&self, id: u64, commit: bool) -> u64;
}
