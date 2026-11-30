//! Prepare stable borrowed field views and time the checked framework's calls.
mod timing;
mod verification;
mod workload;
use api::PluginTraitADyn;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let factory = api::load(
        &directory.join("libcomplex_value_calls_borrowed_multiple_arguments_stabby_plugin_a.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = unsafe { factory() };
    let records = verification::inputs();
    let expected: Vec<_> = records.iter().map(workload::Record::digest).collect();
    let tags: Vec<Vec<api::Str<'_>>> = records
        .iter()
        .map(|record| {
            record
                .payload
                .tags
                .iter()
                .map(|tag| tag.as_str().into())
                .collect()
        })
        .collect();
    let inputs: Vec<_> = records
        .iter()
        .zip(&tags)
        .map(|(record, tags)| api::Record {
            header: api::Header {
                id: record.header.id,
                title: record.header.title.as_str().into(),
            },
            payload: api::Payload {
                tags: tags.as_slice().into(),
                values: record.payload.values.as_slice().into(),
            },
        })
        .collect();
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
                input.header.title.as_str().as_bytes(),
                input
                    .payload
                    .tags
                    .as_slice()
                    .iter()
                    .map(|tag| tag.as_str().as_bytes()),
                input.payload.values.as_slice(),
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
