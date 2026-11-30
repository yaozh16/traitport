//! Plugin state and method implementation.
struct PluginA3 {
    seed: u64,
}
impl PluginA3 {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_mul(self.seed | 1).wrapping_add(31)
    }
}
impl api::PluginTraitA for PluginA3 {
    fn create(seed: u64) -> Self {
        Self::new(seed)
    }
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
traitport::export!(heap; api::PluginTraitAModule => PluginA3);
