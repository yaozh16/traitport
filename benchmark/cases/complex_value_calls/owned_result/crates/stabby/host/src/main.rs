//! Time complete result construction, consumption and release.
mod consumer;
mod timing;
mod verification;
use api::PluginTraitADyn;
use timing::{Run, Stamp};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let path = directory.join("libcomplex_value_calls_owned_result_stabby_plugin_a.so");
    let factory = api::load(&path);
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = unsafe { factory(0) };
    let build = |request| object.build(request);
    verification::verify(build);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        consumer::run(iterations, build)
    });
}
