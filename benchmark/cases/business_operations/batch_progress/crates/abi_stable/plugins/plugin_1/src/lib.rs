//! Advance progress only for successful completions.
use abi_stable::prefix_type::PrefixTypeTrait;

struct Service;

impl api::Operation for Service {
    fn complete(&self, id: u64) -> bool {
        id % 8 != 3
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service, abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
