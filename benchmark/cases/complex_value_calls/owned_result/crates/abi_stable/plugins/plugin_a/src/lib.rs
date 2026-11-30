//! Construct reports directly in abi_stable owning containers.
mod business;
mod constants;
use abi_stable::prefix_type::PrefixTypeTrait;
struct Producer;
impl api::PluginTraitA for Producer {
    fn build(&self, request: u64) -> api::Report {
        business::build(request)
    }
}
extern "C" fn create(_: u64) -> api::Object {
    api::PluginTraitA_TO::from_value(Producer, abi_stable::sabi_trait::TD_Opaque)
}
#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
