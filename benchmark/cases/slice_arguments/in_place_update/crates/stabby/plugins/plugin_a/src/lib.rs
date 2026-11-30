//! Framework adapter for this implementation's in-place update workload.
mod business;
use business::Calibration;
impl api::PluginTraitA for Calibration {
    extern "C" fn apply(&self, values: stabby::slice::SliceMut<'_, u64>) {
        Calibration::apply(self, values.into());
    }
}
#[stabby::export]
pub unsafe extern "C" fn create(offset: u64) -> api::Object {
    stabby::boxed::Box::new(Calibration::new(offset)).into()
}
