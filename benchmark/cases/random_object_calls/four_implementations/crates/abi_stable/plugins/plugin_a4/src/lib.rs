//! Plugin state and method implementation.
struct PluginA4 {
    seed: u64,
}
impl PluginA4 {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        (input ^ self.seed).rotate_right(17).wrapping_add(97)
    }
}
use abi_stable::prefix_type::PrefixTypeTrait;
impl api::PluginTraitA for PluginA4 {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
extern "C" fn create(seed: u64) -> api::Object {
    api::PluginTraitA_TO::from_value(PluginA4::new(seed), abi_stable::sabi_trait::TD_Opaque)
}
#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
