//! Each plugin instance creates its child through the supplied library path.
#[path = "../../../../../layer.rs"]
mod layer;
use layer::{Input, Layer};
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

struct PluginA(Layer<api::Object>);

impl PluginA {
    fn new(depth: u32, path: &[u8], seed: u64) -> Self {
        Self(Layer::new(depth, seed, |remaining, next_seed| {
            let factory = api::load(Path::new(OsStr::from_bytes(path)));
            api::create(factory, remaining, path, next_seed)
        }))
    }
    fn evaluate(&self, input: &Input) -> u64 {
        self.0.call(input, |child, input| child.call(input))
    }
}
unsafe extern "C" fn create(depth: u32, path: *const u8, length: usize, seed: u64) -> *mut () {
    let path = unsafe { std::slice::from_raw_parts(path, length) };
    Box::into_raw(Box::new(PluginA::new(depth, path, seed))).cast()
}
unsafe extern "C" fn call(state: *const (), input: *const [u64; 2]) -> u64 {
    unsafe { &*state.cast::<PluginA>() }.evaluate(unsafe { &*input })
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<PluginA>()) });
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    call,
    destroy,
};
