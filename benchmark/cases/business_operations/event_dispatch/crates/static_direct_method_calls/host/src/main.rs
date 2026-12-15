mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
#[derive(Default)]
struct Service1;
impl Service1 {
    fn handle(&self, id: u64, fields: u64) -> u64 {
        id.rotate_left(7) ^ fields
    }
}
fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = Service1::default();
    let registry = std::collections::BTreeMap::from([("start", (1u64, 1u64)), ("end", (2, 3))]);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let name = black_box(["start", "end", "other", "end"][i as usize % 4]);
            let fields = black_box([1, 1, 3, 3][i as usize % 4]);
            let result = match registry.get(name) {
                None => 11,
                Some(&(id, required)) if fields & required == required => {
                    service.handle(id, fields)
                }
                Some(_) => 12,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
