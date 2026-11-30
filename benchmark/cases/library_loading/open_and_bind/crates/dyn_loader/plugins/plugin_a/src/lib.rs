//! Plugin state and method implementation.
struct PluginA {
    seed: u64,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.seed)
    }
}
impl api::PluginTraitA for PluginA {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|seed| {
        api::Object::new(PluginA::new(seed))
    }))
}
