//! Plugin state and method implementation.
struct CallbackCaller {
    seed: u64,
    callback: api::Callback,
}
impl CallbackCaller {
    fn new(seed: u64, callback: api::Callback) -> Self {
        Self { seed, callback }
    }
    fn calculate(&self, input: u64) -> u64 {
        let local = input.wrapping_add(self.seed);
        self.callback
            .invoke(local)
            .rotate_left(3)
            .wrapping_add(self.seed)
    }
}
use abi_stable::prefix_type::PrefixTypeTrait;
impl api::PluginTraitA for CallbackCaller {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
extern "C" fn create(seed: u64, callback: api::Callback) -> api::Object {
    api::PluginTraitA_TO::from_value(
        CallbackCaller::new(seed, callback),
        abi_stable::sabi_trait::TD_Opaque,
    )
}
#[abi_stable::export_root_module]
pub fn factory() -> api::CallerFactory_Ref {
    api::CallerFactory { create }.leak_into_prefix()
}
