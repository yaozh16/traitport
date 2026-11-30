//! Framework adapter for this implementation's in-place update workload.
mod business;
use business::Calibration;
impl api::PluginTraitA for Calibration {
    fn apply(&self, values: &mut [u64]) {
        Calibration::apply(self, values)
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|offset| {
        api::Object::new(Calibration::new(offset))
    }))
}
