mod timing;
use api::*;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let ids = [1];
    let factories: std::vec::Vec<_> = ids
        .iter()
        .map(|id| unsafe {
            api::load(&run.directory.join(format!(
                "libbusiness_operations_record_batch_dyn_loader_plugin_{}.so",
                id
            )))
        })
        .collect();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factories[0]();
    let records: Vec<Record> = (0..64)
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
