//! Read each ordered list of indices from the same input batch.
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::RSlice;

struct Service;

impl api::Operation for Service {
    fn consume(&self, data: RSlice<'_, u64>, indices: RSlice<'_, u32>) -> u64 {
        indices
            .iter()
            .fold(0u64, |a, &j| a.rotate_left(3) ^ data[j as usize])
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service, abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
