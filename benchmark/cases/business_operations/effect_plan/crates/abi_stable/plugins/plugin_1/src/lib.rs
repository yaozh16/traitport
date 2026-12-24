//! Preserve failed positions while classifying all eight calls.
use abi_stable::prefix_type::PrefixTypeTrait;

struct Service;

impl api::Operation for Service {
    fn classify(&self, id: u64) -> u64 {
        match id % 16 {
            2 => 2,
            11 => 1,
            _ => 0,
        }
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service, abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
