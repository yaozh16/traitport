//! Plugin state and method implementation.
struct CallbackTarget {
    seed: u64,
}
impl CallbackTarget {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.rotate_left(11) ^ self.seed
    }
}
use abi_stable::prefix_type::PrefixTypeTrait;
impl api::PluginTraitA for CallbackTarget {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
extern "C" fn create(seed: u64) -> api::Object {
    api::PluginTraitA_TO::from_value(CallbackTarget::new(seed), abi_stable::sabi_trait::TD_Opaque)
}
#[abi_stable::export_root_module]
pub fn factory() -> api::TargetFactory_Ref {
    api::TargetFactory { create }.leak_into_prefix()
}
