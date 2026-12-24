//! Read every path in the selected prefix of prepared records.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let factory = api::load(
        &run.directory
            .join("libbusiness_operations_record_batch_abi_stable_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = (factory.create())();

    use abi_stable::std_types::{RSlice, RStr};
    let paths: Vec<Vec<String>> = (0..64)
        .map(|id| (0..1 + id % 4).map(|k| format!("path/{id}/{k}")).collect())
        .collect();
    let views: Vec<Vec<_>> = paths
        .iter()
        .map(|row| row.iter().map(|p| RStr::from_str(p)).collect())
        .collect();
    let records: Vec<_> = views
        .iter()
        .enumerate()
        .map(|(id, paths)| api::Record {
            id: id as u64,
            paths: RSlice::from_slice(paths),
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
