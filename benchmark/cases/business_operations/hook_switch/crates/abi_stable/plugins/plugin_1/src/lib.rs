//! Allow, deny or rewrite the input before the host consumes it.
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::{RErr, RNone, ROk, ROption, RResult, RSome};

struct Service;

impl api::Operation for Service {
    fn before(&self, value: u64) -> RResult<ROption<u64>, u64> {
        match value % 8 {
            0 => RErr(value),
            1 => ROk(RSome(value ^ 71)),
            _ => ROk(RNone),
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
