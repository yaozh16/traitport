#[traitport::interface(id = "org.traitport.business.poll_ready", version = 1)]
pub trait Operation {
    fn create() -> Self;
    fn descriptor(&self) -> i32;
    fn signal(&self);
    fn drain(&self) -> u64;
}
