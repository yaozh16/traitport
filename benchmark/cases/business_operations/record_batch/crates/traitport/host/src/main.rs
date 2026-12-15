mod timing;
use api::*;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let ids = [1];
    let images: std::vec::Vec<_> = ids
        .iter()
        .map(|id| unsafe {
            traitport::Library::open(run.directory.join(format!(
                "libbusiness_operations_record_batch_traitport_plugin_{}.so",
                id
            )))
            .unwrap()
        })
        .collect();
    let factories: std::vec::Vec<_> = images
        .iter()
        .map(|image| OperationModule::bind(image.module()).unwrap())
        .collect();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factories[0].create();
    let records: std::vec::Vec<Record> = (0..64)
        .map(|id| Record {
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
            let result = service.inspect(black_box(&records[..[1, 4, 16, 64][i as usize % 4]]));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
