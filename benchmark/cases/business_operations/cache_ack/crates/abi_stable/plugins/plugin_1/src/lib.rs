//! Distinguish an absent acknowledgement from acceptance and rejection.
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::{RErr, RNone, ROk, ROption, RResult, RSlice, RSome, RStr};

struct Service;

impl api::Operation for Service {
    fn submit<'a>(&self, keys: RSlice<'a, RStr<'a>>, id: u64) -> ROption<RResult<u64, u64>> {
        let digest = keys
            .iter()
            .fold(id, |h, s| h.rotate_left(7) ^ s.as_bytes()[0] as u64);
        match id % 8 {
            0 => RNone,
            1 => RSome(RErr(digest)),
            _ => RSome(ROk(digest)),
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
