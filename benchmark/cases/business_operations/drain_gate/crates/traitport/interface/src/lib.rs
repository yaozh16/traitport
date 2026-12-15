#[traitport::interface(id = "org.traitport.business.drain_gate", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn active(&self) -> usize;
    fn pending(&self) -> bool;
}
