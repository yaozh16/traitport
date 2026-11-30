//! One case, one calling convention, one timed operation loop.
mod business;
mod inputs;
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
mod plugins;
fn main() {
    let (run, _directory) = Run::from_args();
    let loading = Stamp::now();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = plugins::create(black_box(inputs::OFFSET));
    let apply = black_box(plugins::Object::apply as fn(&plugins::Object, &mut [u64]));
    let mut inputs = Box::new(inputs::Inputs::new());
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, &mut inputs, |values| {
        apply(&object, values);
    });
}
