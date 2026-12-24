//! Time automatically negotiated borrowing, plugin inspection and scalar consumption.
mod timing;
mod verification;
mod workload;
use api::{Inspector, InspectorModule};
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let factory = load(
        &directory.join("libcomplex_value_calls_borrowed_multiple_arguments_traitport_plugin_a.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = factory.create();
    let records = verification::inputs();
    let expected: Vec<_> = records.iter().map(workload::Record::digest).collect();
    let inputs: Vec<_> = records.into_iter().map(api::Record::from).collect();
    // Prepare the stable input corpus and release the temporary source records before timing.
    verification::verify_adapted(
        &inputs,
        &expected,
        |input| {
            let input = black_box(input);
            object.inspect(&input.header, &input.payload)
        },
        |input| {
            workload::Digest::record(
                input.header.id,
                input.header.title.as_bytes(),
                input.payload.tags.iter().map(|tag| tag.as_bytes()),
                &input.payload.values,
            )
        },
    );
    drop(expected);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |count| {
        workload::run(count, |index| {
            let input = black_box(&inputs[index]);
            object.inspect(&input.header, &input.payload)
        })
    });
}

fn load(path: &std::path::Path) -> InspectorModule<'static> {
    let image = Box::leak(Box::new(unsafe { traitport::Library::open(path) }.unwrap()));
    InspectorModule::bind(image.module()).unwrap()
}
