//! Resolve the requested providers and include the first result in startup.
use abi_stable::prefix_type::PrefixTypeTrait;

struct Service;

impl api::Operation for Service {
    fn apply(&self, x: u64) -> u64 {
        x.rotate_left(5) ^ 1
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service, abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
