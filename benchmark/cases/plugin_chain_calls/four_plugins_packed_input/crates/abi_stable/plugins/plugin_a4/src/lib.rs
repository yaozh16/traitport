//! Plugin state and method implementation.
#[path = "../../../../../stages/plugin_a4.rs"]
mod stage;
struct PluginA4 {
    stage: stage::State,
}
impl PluginA4 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        let _ = directory;
        Self {
            stage: stage::State::new(seed),
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.stage.call(input)
    }
}
use abi_stable::prefix_type::PrefixTypeTrait;
impl api::PluginTraitA for PluginA4 {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
extern "C" fn create(seed: u64, directory: abi_stable::std_types::RSlice<'_, u8>) -> api::Object {
    let directory = directory.as_slice();
    api::PluginTraitA_TO::from_value(
        PluginA4::new(seed, directory),
        abi_stable::sabi_trait::TD_Opaque,
    )
}
#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
