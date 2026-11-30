//! Plugin state and method implementation.
struct PluginA1 {
    seed: u64,
}
impl PluginA1 {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.seed)
    }
}
impl api::PluginTraitA for PluginA1 {
    extern "C" fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
#[stabby::export]
pub unsafe extern "C" fn create(seed: u64) -> api::Object {
    stabby::boxed::Box::new(PluginA1::new(seed)).into()
}
