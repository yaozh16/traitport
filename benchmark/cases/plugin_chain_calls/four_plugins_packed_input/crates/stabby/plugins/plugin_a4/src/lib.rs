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
    extern "C" fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
#[stabby::export]
pub unsafe extern "C" fn create(seed: u64, directory: *const u8, length: usize) -> api::Object {
    let directory = unsafe { std::slice::from_raw_parts(directory, length) };
    stabby::boxed::Box::new(PluginA4::new(seed, directory)).into()
}
