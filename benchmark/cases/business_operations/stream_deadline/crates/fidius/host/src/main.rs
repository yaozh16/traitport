//! Classify scripted transport events against first-byte and idle deadlines using a virtual elapsed time. Distinguish timeout, transport error, end and data. No timer or network waits.

mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let plugin = api::load(
        &run.directory
            .join("libbusiness_operations_stream_deadline_fidius_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();

    let service = api::create(plugin);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = service
                .next(
                    &black_box(i % 2 == 0),
                    &black_box(i % 13),
                    &black_box(i % 3),
                )
                .unwrap();
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
