//! Plugin state and method implementation.
struct PluginA {
    seed: u64,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, inputs: &[u64]) -> u64 {
        inputs.iter().fold(0u64, |sum, &input| {
            sum.wrapping_add(input.wrapping_add(self.seed))
        })
    }
}
impl api::PluginTraitA for PluginA {
    extern "C" fn call(&self, inputs: stabby::slice::Slice<'_, u64>) -> u64 {
        self.calculate(inputs.as_slice())
    }
}
#[stabby::export]
pub unsafe extern "C" fn create(seed: u64) -> api::Object {
    stabby::boxed::Box::new(PluginA::new(seed)).into()
}
