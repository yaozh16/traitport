use traitport::interface;

#[interface(id = "org.traitport.examples.samples", version = 1)]
pub trait Calibration {
    fn create(offset: u64) -> Self;
    fn apply(&self, readings: &mut [u64]);
}
