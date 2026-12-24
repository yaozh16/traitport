//! Read every path in the selected prefix of prepared records.
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::RSlice;

struct Service;

impl api::Operation for Service {
    fn inspect<'a>(&self, records: RSlice<'a, api::Record<'a>>) -> u64 {
        records.iter().fold(0u64, |h, r| {
            r.paths
                .iter()
                .flat_map(|s| s.as_bytes())
                .fold(h ^ r.id, |h, &b| h.rotate_left(3) ^ b as u64)
        })
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service, abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
