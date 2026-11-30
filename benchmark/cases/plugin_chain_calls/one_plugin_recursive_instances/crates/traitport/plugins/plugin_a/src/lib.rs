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
impl api::PluginTraitA for PluginA {
    fn create(depth: u32, path: &[u8], seed: u64) -> Self {
        Self::new(depth, path, seed)
    }
    fn call(&self, input: &[u64; 2]) -> u64 {
        self.evaluate(input)
    }
}
traitport::export!(heap; api::PluginTraitAModule => PluginA);
