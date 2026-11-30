//! Plugin state and method implementation.
struct PluginA4 {
    seed: u64,
}
impl PluginA4 {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        (input ^ self.seed).rotate_right(17).wrapping_add(97)
    }
}
impl api::PluginTraitA for PluginA4 {
    extern "C" fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
#[stabby::export]
pub unsafe extern "C" fn create(seed: u64) -> api::Object {
    stabby::boxed::Box::new(PluginA4::new(seed)).into()
}
