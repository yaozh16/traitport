//! Classify the scripted event using the first or idle deadline.
use abi_stable::prefix_type::PrefixTypeTrait;

struct Service;

impl api::Operation for Service {
    fn next(&self, first: bool, elapsed: u64, event: u64) -> u64 {
        if elapsed >= if first { 10 } else { 4 } {
            if first {
                1
            } else {
                2
            }
        } else {
            match event {
                0 => 3,
                1 => 4,
                _ => 5,
            }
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
