//! Each plugin instance creates its child through the supplied library path.
#[path = "../../../../../layer.rs"]
mod layer;
use api::PluginTraitADyn;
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
impl api::PluginTraitA for PluginA {
    extern "C" fn call(&self, input: &[u64; 2]) -> u64 {
        self.evaluate(input)
    }
}
#[stabby::export]
pub unsafe extern "C" fn create(
    depth: u32,
    path: *const u8,
    length: usize,
    seed: u64,
) -> api::Object {
    let path = unsafe { std::slice::from_raw_parts(path, length) };
    stabby::boxed::Box::new(PluginA::new(depth, path, seed)).into()
}
