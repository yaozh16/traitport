#[traitport::interface(id = "org.traitport.business.effect_plan", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn classify(&self, id: u64) -> u64;
}
