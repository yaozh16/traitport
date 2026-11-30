//! One case, one calling convention, one timed operation loop.
mod inputs;
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let factory = api::load(
        &directory.join("libslice_arguments_in_place_update_c_abi_shared_library_plugin_a.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = unsafe { api::Object::new(factory, black_box(inputs::OFFSET)) };
    let mut inputs = Box::new(inputs::Inputs::new());
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, &mut inputs, |values| {
        object.apply(values);
    });
}
