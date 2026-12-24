//! Inspect a prepared prefix of 1, 4, 16 or 64 records, including every byte of every path. No database work.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

use api::OperationDyn;
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Load a trusted case-specific cdylib and check its factory signature.
    let factory = unsafe {
        api::load(
            &run.directory
                .join("libbusiness_operations_record_batch_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let records: Vec<api::Record> = (0..64)
        .map(|id| api::Record {
            id,
            paths: (0..1 + id % 4)
                .map(|k| format!("path/{id}/{k}").into())
                .collect(),
        })
        .collect();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result =
                service.inspect(black_box(&records[..[1, 4, 16, 64][i as usize % 4]]).into());
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
