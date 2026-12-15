mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
pub struct Record {
    pub id: u64,
    pub paths: Vec<String>,
}
#[derive(Default)]
struct Service1;
impl Service1 {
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
    let service = Service1::default();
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
