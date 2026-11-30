//! Each Wasm instance owns one layer and calls the next instance through its imports.
#[path = "../../../../../layer.rs"]
mod layer;
use layer::Layer;
#[link(wasm_import_module = "child")]
extern "C" {
    #[link_name = "create"]
    fn create_child(depth: u32, seed: u64) -> u32;
    #[link_name = "call"]
    fn call_child(state: u32, base: u64, factor: u64) -> u64;
    #[link_name = "destroy"]
    fn destroy_child(state: u32);
}
pub struct Child(u32);
impl Drop for Child {
    fn drop(&mut self) {
        unsafe { destroy_child(self.0) }
    }
}
#[no_mangle]
pub extern "C" fn create(depth: u32, seed: u64) -> *mut Layer<Child> {
    Box::into_raw(Box::new(Layer::new(depth, seed, |remaining, next_seed| {
        Child(unsafe { create_child(remaining, next_seed) })
    })))
}
#[no_mangle]
pub unsafe extern "C" fn call(state: *const Layer<Child>, base: u64, factor: u64) -> u64 {
    unsafe { &*state }.call(&[base, factor], |child, input| unsafe {
        call_child(child.0, input[0], input[1])
    })
}
#[no_mangle]
pub unsafe extern "C" fn destroy(state: *mut Layer<Child>) {
    drop(unsafe { Box::from_raw(state) });
}
