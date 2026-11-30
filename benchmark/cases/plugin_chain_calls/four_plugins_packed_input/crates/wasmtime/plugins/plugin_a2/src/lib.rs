//! Plugin state and method implementation.
#[path = "../../../../../stages/plugin_a2.rs"]
mod stage;
#[link(wasm_import_module = "child")]
extern "C" {
    #[link_name = "create"]
    fn create_child(seed: u64) -> u32;
    #[link_name = "call"]
    fn call_child(child: u32, input: u64) -> u64;
    #[link_name = "destroy"]
    fn destroy_child(child: u32);
}
pub struct PluginA2 {
    stage: stage::State,
    next: u32,
}
impl PluginA2 {
    fn new(seed: u64) -> Self {
        Self {
            stage: stage::State::new(seed),
            next: unsafe { create_child(seed.wrapping_add(1)) },
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        self.stage
            .call(input, |input| unsafe { call_child(self.next, input) })
    }
}
impl Drop for PluginA2 {
    fn drop(&mut self) {
        unsafe { destroy_child(self.next) }
    }
}

#[no_mangle]
pub extern "C" fn create(seed: u64) -> *mut PluginA2 {
    Box::into_raw(Box::new(PluginA2::new(seed)))
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const PluginA2, input: u64) -> u64 {
    unsafe { &*state }.calculate(input)
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut PluginA2) {
    drop(unsafe { Box::from_raw(state) });
}
