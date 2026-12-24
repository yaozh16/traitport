//! Borrow record batch through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct Record {
    id: u64,
    paths: Vec<String>,
}
struct RecordInspector;
impl RecordInspector {
    fn inspect(&self, records: &[Record]) -> u64 {
        records.iter().fold(0u64, |h, r| {
            r.paths
                .iter()
                .flat_map(|s| s.as_bytes())
                .fold(h ^ r.id, |h, &b| h.rotate_left(3) ^ b as u64)
        })
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = RecordInspector;
    // Resolve each method once and keep the target opaque to the optimizer.
    let inspect = black_box(RecordInspector::inspect as fn(&RecordInspector, &[Record]) -> u64);
    let records: Vec<Record> = (0..64)
        .map(|id| Record {
            id,
            paths: (0..1 + id % 4).map(|k| format!("path/{id}/{k}")).collect(),
        })
        .collect();
    let preparation = start.elapsed();
    // Borrow a prepared prefix and consume every nested path.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = inspect(
                &service,
                black_box(&records[..[1, 4, 16, 64][i as usize % 4]]),
            );
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
