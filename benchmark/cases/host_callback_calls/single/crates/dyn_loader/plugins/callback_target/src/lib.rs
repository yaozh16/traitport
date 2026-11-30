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
impl api::PluginTraitA for CallbackTarget {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|seed, _callback| {
        api::Object::new(CallbackTarget::new(seed))
    }))
}
