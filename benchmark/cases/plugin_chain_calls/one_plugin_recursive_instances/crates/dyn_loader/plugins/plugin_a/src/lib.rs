//! Each plugin instance creates its child through the supplied library path.
#[path = "../../../../../layer.rs"]
mod layer;
use layer::{Input, Layer};
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

struct PluginA(Layer<api::Object>);

impl PluginA {
    fn new(depth: u32, path: &[u8], seed: u64) -> Self {
        Self(Layer::new(depth, seed, |remaining, next_seed| {
            let factory = unsafe { api::load(Path::new(OsStr::from_bytes(path))) };
            factory(remaining, path, next_seed)
        }))
    }
    fn evaluate(&self, input: &Input) -> u64 {
        self.0.call(input, |child, input| child.call(input))
    }
}
impl api::PluginTraitA for PluginA {
    fn call(&self, input: &[u64; 2]) -> u64 {
        self.evaluate(input)
    }
}

#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|depth, path, seed| {
        api::Object::new(PluginA::new(depth, path, seed))
    }))
}
