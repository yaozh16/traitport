//! Plugin state and method implementation.
struct PluginA {
    words: Box<[u64; 64]>,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self {
            words: Box::new(std::array::from_fn(|i| seed.wrapping_add(i as u64 * 7919))),
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.words[input as usize & 63])
    }
}
use abi_stable::prefix_type::PrefixTypeTrait;
impl api::PluginTraitA for PluginA {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
extern "C" fn create(seed: u64) -> api::Object {
    api::PluginTraitA_TO::from_value(PluginA::new(seed), abi_stable::sabi_trait::TD_Opaque)
}
#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
