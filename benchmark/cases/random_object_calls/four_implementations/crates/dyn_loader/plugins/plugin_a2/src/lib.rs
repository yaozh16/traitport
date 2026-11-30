//! Plugin state and method implementation.
struct PluginA2 {
    seed: u64,
}
impl PluginA2 {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.rotate_left(11) ^ self.seed
    }
}
impl api::PluginTraitA for PluginA2 {
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}

#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|seed| {
        api::Object::new(PluginA2::new(seed))
    }))
}
