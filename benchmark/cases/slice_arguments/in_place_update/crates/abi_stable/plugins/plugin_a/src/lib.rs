//! Framework adapter for this implementation's in-place update workload.
mod business;
use abi_stable::prefix_type::PrefixTypeTrait;
use business::Calibration;
impl api::PluginTraitA for Calibration {
    fn apply(&self, values: abi_stable::std_types::RSliceMut<'_, u64>) {
        Calibration::apply(self, values.into());
    }
}
extern "C" fn create(offset: u64) -> api::Object {
    api::PluginTraitA_TO::from_value(Calibration::new(offset), abi_stable::sabi_trait::TD_Opaque)
}
#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
