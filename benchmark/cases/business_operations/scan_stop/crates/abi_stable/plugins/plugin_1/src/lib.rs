//! Stop producing rows as soon as the visitor declines another delivery.
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::RSlice;

struct Service;

impl api::Operation for Service {
    fn scan(&self, seed: u64, mut visitor: api::VisitorRef<'_>) -> usize {
        if !visitor.accept(RSlice::from_slice(&[])) {
            return 0;
        }
        for j in 0..64 {
            let row = seed.wrapping_add(j).to_le_bytes();
            if !visitor.accept(RSlice::from_slice(&row)) {
                return j as usize + 1;
            }
        }
        64
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service, abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
