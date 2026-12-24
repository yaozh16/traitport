//! Preserve the successful prefix unless the caller requested an atomic write.
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::RSlice;

#[derive(Default)]
struct Service {
    value: std::cell::Cell<u64>,
}

impl api::Operation for Service {
    fn write(&self, values: RSlice<'_, u64>, atomic: bool) -> u64 {
        let mut state = self.value.get();
        for &item in values.iter() {
            if item == 0 {
                return self.value.get();
            }
            state = state.rotate_left(3) ^ item;
            if !atomic {
                self.value.set(state);
            }
        }
        self.value.set(state);
        state
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service::default(), abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
