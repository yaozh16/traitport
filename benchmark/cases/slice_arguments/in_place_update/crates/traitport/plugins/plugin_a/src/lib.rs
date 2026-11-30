//! Framework adapter for this implementation's in-place update workload.
mod business;
use business::Calibration;
impl api::PluginTraitA for Calibration {
    fn create(offset: u64) -> Self {
        Self::new(offset)
    }
    fn apply(&self, values: &mut [u64]) {
        Calibration::apply(self, values)
    }
}
traitport::export!(api::PluginTraitAModule => Calibration);
