//! Plugin state and method implementation.
struct PluginA {
    seed: u64,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, inputs: &[u64; 31]) -> u64 {
        inputs.iter().fold(0u64, |sum, &input| {
            sum.wrapping_add(input.wrapping_add(self.seed))
        })
    }
}
impl api::PluginTraitA for PluginA {
    fn call(&self, inputs: &[u64; 31]) -> u64 {
        self.calculate(inputs)
    }
}

#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|seed| {
        api::Object::new(PluginA::new(seed))
    }))
}
