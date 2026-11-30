//! One case, one calling convention, one timed operation loop.
#[path = "../../../../inputs.rs"]
mod inputs;
#[path = "../../../../timing.rs"]
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
mod plugins;
fn main() {
    let (run, _) = Run::from_args();
    let loading = Stamp::now();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = plugins::create(black_box(17));
    let inputs = inputs::samples(black_box(17));
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        inputs::call_batch(&inputs, iterations, |input| object.call(input))
    });
}
