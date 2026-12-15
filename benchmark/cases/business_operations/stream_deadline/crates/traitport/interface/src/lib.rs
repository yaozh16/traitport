#[traitport::interface(id = "org.traitport.business.stream_deadline", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn next(&self, first: bool, elapsed: u64, event: u64) -> u64;
}
