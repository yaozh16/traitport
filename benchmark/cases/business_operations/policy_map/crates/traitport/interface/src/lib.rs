#[traitport::interface(id = "org.traitport.business.policy_map", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn evaluate(&self, fields: &[u8]) -> u64;
}
