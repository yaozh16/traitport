//! Plugin state and method implementation.
#[path = "../../../../../stages/plugin_a4.rs"]
mod stage;
struct PluginA4 {
    stage: stage::State,
}
impl PluginA4 {
    fn new(seed: u64, directory: &[u8]) -> Self {
        let _ = directory;
        Self {
            stage: stage::State::new(seed),
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.stage.call(input)
    }
}
impl api::PluginTraitA for PluginA4 {
    fn create(seed: u64, directory: &[u8]) -> Self {
        Self::new(seed, directory)
    }
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
traitport::export!(heap; api::PluginTraitAModule => PluginA4);
