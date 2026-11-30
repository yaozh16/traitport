//! Prepare stable borrowed descriptors, then time one C ABI inspection per record.
mod timing;
mod verification;
mod workload;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let factory = api::load(&directory.join(
        "libcomplex_value_calls_borrowed_multiple_arguments_c_abi_shared_library_plugin_a.so",
    ));
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = unsafe { api::Object::new(factory) };
    let records = verification::inputs();
    let expected: Vec<_> = records.iter().map(workload::Record::digest).collect();
    let tags: Vec<Vec<_>> = records
        .iter()
        .map(|record| {
            record
                .payload
                .tags
                .iter()
                .map(|tag| api::Slice::new(tag.as_bytes()))
                .collect()
        })
        .collect();
    let inputs: Vec<_> = records
        .iter()
        .zip(&tags)
        .map(|(record, tags)| api::Record {
            header: api::Header {
                id: record.header.id,
                title: api::Slice::new(record.header.title.as_bytes()),
            },
            payload: api::Payload {
                tags: api::Slice::new(tags),
                values: api::Slice::new(&record.payload.values),
            },
        })
        .collect();
    // Source records and descriptor vectors outlive every call and never move their allocations.
    verification::verify_adapted(
        &inputs,
        &expected,
        |input| unsafe {
            let input = black_box(input);
            object.inspect(&input.header, &input.payload)
        },
        |input| unsafe {
            workload::Digest::record(
                input.header.id,
                input.header.title.as_slice(),
                input
                    .payload
                    .tags
                    .as_slice()
                    .iter()
                    .map(|tag| tag.as_slice()),
                input.payload.values.as_slice(),
            )
        },
    );
    drop(expected);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |count| {
        workload::run(count, |index| unsafe {
            let input = black_box(&inputs[index]);
            object.inspect(&input.header, &input.payload)
        })
    });
}
