//! Time complete result construction, consumption and release.
mod consumer;
mod timing;
mod verification;
use api::{Producer, ProducerModule};
use timing::{Run, Stamp};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let path = directory.join("libcomplex_value_calls_owned_result_traitport_plugin_a.so");
    let factory = load(&path);
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = factory.create();
    let build = |request| object.build(request);
    verification::verify(build);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        consumer::run(iterations, build)
    });
}

fn load(path: &std::path::Path) -> ProducerModule<'static> {
    let image = Box::leak(Box::new(unsafe { traitport::Library::open(path) }.unwrap()));
    ProducerModule::bind(image.module()).unwrap()
}
