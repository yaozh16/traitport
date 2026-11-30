//! One case, one calling convention, one timed operation loop.
mod inputs;
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let factory =
        api::load(&directory.join("libslice_arguments_in_place_update_fidius_plugin_a.so"));
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = api::create(factory, &black_box(inputs::OFFSET));
    let mut inputs = Box::new(inputs::Inputs::new());
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, &mut inputs, |values| {
        // The public call_method API encodes this borrowed slice like the plugin's
        // Vec argument, avoiding an otherwise unnecessary host Vec allocation.
        let updated: Vec<u64> = object
            .handle()
            .call_method(api::__fidius_PluginTraitA::METHOD_APPLY, &(&*values,))
            .unwrap();
        // Copy-back and reply destruction remain in this measured operation.
        values.copy_from_slice(&updated);
    });
}
