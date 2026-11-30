//! One case, one calling convention, one timed operation loop.
mod inputs;
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let factory =
        api::load(&directory.join("libslice_arguments_in_place_update_traitport_plugin_a.so"));
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = factory.create(black_box(inputs::OFFSET));
    let apply = factory.bind_apply(&object).unwrap();
    let mut inputs = Box::new(inputs::Inputs::new());
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, &mut inputs, |values| {
        apply(values);
    });
}
