//! Time complete result construction, consumption and release.
mod consumer;
mod timing;
mod verification;
use timing::{Run, Stamp};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let path = directory.join("libcomplex_value_calls_owned_result_fidius_plugin_a.so");
    let factory = api::load(&path);
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = api::create(factory, &0);
    let build = |request| object.build(&request).unwrap();
    verification::verify(build);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        consumer::run(iterations, build)
    });
}
