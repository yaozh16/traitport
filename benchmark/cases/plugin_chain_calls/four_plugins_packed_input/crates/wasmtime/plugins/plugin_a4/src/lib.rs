//! Plugin state and method implementation.
#[path = "../../../../../stages/plugin_a4.rs"]
mod stage;
pub struct PluginA4 {
    stage: stage::State,
}
impl PluginA4 {
    fn new(seed: u64) -> Self {
        Self {
            stage: stage::State::new(seed),
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.stage.call(input)
    }
}

#[no_mangle]
pub extern "C" fn create(seed: u64) -> *mut PluginA4 {
    Box::into_raw(Box::new(PluginA4::new(seed)))
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const PluginA4, input: u64) -> u64 {
    unsafe { &*state }.calculate(input)
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut PluginA4) {
    drop(unsafe { Box::from_raw(state) });
}
