//! Plugin state and method implementation.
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
        let local = input.wrapping_add(self.seed);
        self.callback
            .call(local)
            .rotate_left(3)
            .wrapping_add(self.seed)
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
