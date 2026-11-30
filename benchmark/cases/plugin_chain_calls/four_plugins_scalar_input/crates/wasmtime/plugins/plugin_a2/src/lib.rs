//! Plugin state and method implementation.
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
    seed: u64,
    next: u32,
}
impl PluginA2 {
    fn new(seed: u64) -> Self {
        Self {
            seed,
            next: unsafe { create_child(seed.wrapping_add(1)) },
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        let local = input.rotate_left(11) ^ self.seed;
        unsafe { call_child(self.next, local) }
            .rotate_left(3)
            .wrapping_add(self.seed)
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
