#[traitport::interface(id = "org.traitport.business.assemble_pair", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn apply(&self, x: u64) -> u64;
}
