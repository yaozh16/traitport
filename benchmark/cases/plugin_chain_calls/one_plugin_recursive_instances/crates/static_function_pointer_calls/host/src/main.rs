//! Statically linked plugin instances form the same recursive chain.
#[path = "../../../../layer.rs"]
mod layer;
#[path = "../../../../timing.rs"]
mod timing;
use layer::{Input, Layer};
use timing::{Run, Stamp};
struct PluginA(Layer<Binding>);
struct Binding {
    state: Box<PluginA>,
    call: fn(&PluginA, &Input) -> u64,
}
impl Binding {
    fn new(depth: u32, seed: u64) -> Self {
        Self {
            state: Box::new(PluginA(Layer::new(depth, seed, Self::new))),
            call: std::hint::black_box(PluginA::call),
        }
    }
    fn call(&self, input: &Input) -> u64 {
        (self.call)(&self.state, input)
    }
}
impl PluginA {
    fn call(&self, input: &Input) -> u64 {
        self.0.call(input, |child, input| child.call(input))
    }
}

fn main() {
    let (run, _, _) = Run::from_args();
    let loading = Stamp::now().elapsed();
    let preparing = Stamp::now();
    let root = Binding::new(run.depth.get(), run.seed);
    run.measure_calls(loading, preparing.elapsed(), |input| root.call(input));
}
