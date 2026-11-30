//! Plugin state and method implementation.
#[path = "../../../../../stages/plugin_a3.rs"]
mod stage;
struct PluginA3 {
    stage: stage::State,
    next: api::Object,
}
impl PluginA3 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(directory))
            .join("libplugin_chain_calls_four_plugins_packed_input_abi_stable_plugin_a4.so");
        let factory = api::load(&path);
        let next = (factory.create())(seed.wrapping_add(1), directory.into());
        Self {
            stage: stage::State::new(seed),
            next,
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.stage.call(input, |input| self.next.call(input))
    }
}
use abi_stable::prefix_type::PrefixTypeTrait;
impl api::PluginTraitA for PluginA3 {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
extern "C" fn create(seed: u64, directory: abi_stable::std_types::RSlice<'_, u8>) -> api::Object {
    let directory = directory.as_slice();
    api::PluginTraitA_TO::from_value(
        PluginA3::new(seed, directory),
        abi_stable::sabi_trait::TD_Opaque,
    )
}
#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
