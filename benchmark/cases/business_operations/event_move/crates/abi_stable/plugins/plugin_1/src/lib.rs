//! Transfer ownership of the payload even when the operation rejects it.
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::{RErr, ROk, RResult};

struct Service;

impl api::Operation for Service {
    fn append(&self, event: api::Event) -> RResult<u64, u64> {
        if event.id % 8 == 0 {
            RErr(event.id)
        } else {
            ROk(event
                .bytes
                .iter()
                .fold(event.id, |a, &b| a.wrapping_add(b as u64)))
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
