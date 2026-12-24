//! Discard the first four increments before presenting the retried stream.
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::RSlice;

struct Service;

impl api::Operation for Service {
    fn stream(&self, seed: u64, mut visitor: api::VisitorRef<'_>) -> u64 {
        for j in 0..4 {
            if !visitor.accept(RSlice::from_slice(&(seed + j).to_le_bytes())) {
                return 0;
            }
        }
        if !visitor.accept(RSlice::from_slice(&[])) {
            return 0;
        }
        for j in 0..8 {
            if !visitor.accept(RSlice::from_slice(&(seed + j + 17).to_le_bytes())) {
                return 0;
            }
        }
        seed + 24
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service, abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
