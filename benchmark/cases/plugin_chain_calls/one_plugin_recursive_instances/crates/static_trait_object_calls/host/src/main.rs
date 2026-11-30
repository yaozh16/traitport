//! Statically linked plugin instances form the same recursive chain.
#[path = "../../../../layer.rs"]
mod layer;
#[path = "../../../../timing.rs"]
mod timing;
use layer::{Input, Layer};
use timing::{Run, Stamp};
trait PluginTraitA {
    fn call(&self, input: &Input) -> u64;
}
struct PluginA(Layer<Box<dyn PluginTraitA>>);
impl PluginA {
    fn create(depth: u32, seed: u64) -> Box<dyn PluginTraitA> {
        std::hint::black_box(
            Box::new(Self(Layer::new(depth, seed, Self::create))) as Box<dyn PluginTraitA>
        )
    }
}
impl PluginTraitA for PluginA {
    fn call(&self, input: &Input) -> u64 {
        self.0.call(input, |child, input| child.call(input))
    }
}

fn main() {
    let (run, _, _) = Run::from_args();
    let loading = Stamp::now().elapsed();
    let preparing = Stamp::now();
    let root = PluginA::create(run.depth.get(), run.seed);
    run.measure_calls(loading, preparing.elapsed(), |input| root.call(input));
}
