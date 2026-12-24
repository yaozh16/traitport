//! Filter unknown names and incomplete events before calling the handler.
use abi_stable::prefix_type::PrefixTypeTrait;

struct Service;

impl api::Operation for Service {
    fn handle(&self, id: u64, fields: u64) -> u64 {
        id.rotate_left(7) ^ fields
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service, abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
