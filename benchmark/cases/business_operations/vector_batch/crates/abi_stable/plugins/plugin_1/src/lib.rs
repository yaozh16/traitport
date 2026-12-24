//! Produce owned vectors and consume all float bits after checking the row count.
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::{RSlice, RStr, RVec};

struct Service;

impl api::Operation for Service {
    fn embed<'a>(&self, texts: RSlice<'a, RStr<'a>>, width: u64) -> RVec<RVec<f32>> {
        texts
            .iter()
            .map(|s| {
                let seed = s
                    .as_bytes()
                    .iter()
                    .fold(0u32, |a, &b| a.wrapping_add(b as u32));
                (0..width).map(|j| (seed + j as u32) as f32).collect()
            })
            .collect()
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service, abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
