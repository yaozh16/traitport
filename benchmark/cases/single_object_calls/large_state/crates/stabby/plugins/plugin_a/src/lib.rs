//! Plugin state and method implementation.
struct PluginA {
    words: Box<[u64; 64]>,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self {
            words: Box::new(std::array::from_fn(|i| seed.wrapping_add(i as u64 * 7919))),
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.words[input as usize & 63])
    }
}
impl api::PluginTraitA for PluginA {
    extern "C" fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
#[stabby::export]
pub unsafe extern "C" fn create(seed: u64) -> api::Object {
    stabby::boxed::Box::new(PluginA::new(seed)).into()
}
