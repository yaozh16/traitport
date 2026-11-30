//! Statically linked plugin instances form the same recursive chain.
#[path = "../../../../layer.rs"]
mod layer;
#[path = "../../../../timing.rs"]
mod timing;
use layer::{Input, Layer};
use timing::{Run, Stamp};
struct PluginA(Layer<Box<PluginA>>);
impl PluginA {
    fn new(depth: u32, seed: u64) -> Self {
        Self(Layer::new(depth, seed, |remaining, next_seed| {
            Box::new(Self::new(remaining, next_seed))
        }))
    }
    fn call(&self, input: &Input) -> u64 {
        self.0.call(input, |child, input| child.call(input))
    }
}

fn main() {
    let (run, _, _) = Run::from_args();
    let loading = Stamp::now().elapsed();
    let preparing = Stamp::now();
    let root = PluginA::new(run.depth.get(), run.seed);
    run.measure_calls(loading, preparing.elapsed(), |input| root.call(input));
}
