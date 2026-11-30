//! Plugin state and method implementation.
struct PluginA3 {
    seed: u64,
    next: api::Object,
}
impl PluginA3 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(directory))
            .join("libplugin_chain_calls_four_plugins_scalar_input_abi_stable_plugin_a4.so");
        let factory = api::load(&path);
        let next = (factory.create())(seed + 1, directory.into());
        Self { seed, next }
    }
    fn calculate(&self, input: u64) -> u64 {
        let local = input.wrapping_mul(self.seed | 1).wrapping_add(31);
        self.next.call(local).rotate_left(3).wrapping_add(self.seed)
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
