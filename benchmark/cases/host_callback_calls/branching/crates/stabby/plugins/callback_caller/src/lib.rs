//! Plugin state and method implementation.
#[path = "../../../../../caller.rs"]
mod caller;
use stabby::closure::Call1Dyn;

struct CallbackCaller {
    seed: u64,
    callback: api::Callback,
}
impl CallbackCaller {
    fn new(seed: u64, callback: api::Callback) -> Self {
        Self { seed, callback }
    }
    fn calculate(&self, input: u64) -> u64 {
        caller::call_callbacks(self.seed, input, |input| self.callback.call(input))
    }
}
impl api::PluginTraitA for CallbackCaller {
    extern "C" fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
#[stabby::export]
pub unsafe extern "C" fn create(seed: u64, callback: api::Callback) -> api::Object {
    stabby::boxed::Box::new(CallbackCaller::new(seed, callback)).into()
}
