//! Check executor identity and detect repeated names in each fresh index.
use abi_stable::prefix_type::PrefixTypeTrait;

struct Service;

impl api::Operation for Service {
    fn describe(&self, id: u64, variant: u64) -> api::Spec {
        api::Spec {
            name: format!("tool-{}", if variant == 0 && id == 31 { 0 } else { id }).into(),
            id,
            executor: if variant == 1 && id == 31 { 0 } else { id },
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
