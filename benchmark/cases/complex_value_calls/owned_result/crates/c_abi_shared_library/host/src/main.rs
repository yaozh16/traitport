//! Consume the C result before releasing its owner through the provider.
mod consumer;
mod timing;
mod verification;
use timing::{Run, Stamp};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let factory = api::load(
        &directory.join("libcomplex_value_calls_owned_result_c_abi_shared_library_plugin_a.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    // This case's provider exports the matching factory and remains loaded until exit.
    let object = unsafe { api::Object::new(factory) };
    let build = |request| object.build(request);
    verification::verify(build);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        consumer::run(iterations, build)
    });
}
