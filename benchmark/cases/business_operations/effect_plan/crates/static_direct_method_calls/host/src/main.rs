mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
#[derive(Default)]
struct Service1;
impl Service1 {
    fn classify(&self, id: u64) -> u64 {
        match id % 16 {
            2 => 2,
            11 => 1,
            _ => 0,
        }
    }
}
fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = Service1::default();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = 0u64;
            for j in 0..8 {
                match service.classify(black_box(i + j)) {
                    2 => result |= 2 << j,
                    1 => result |= 1,
                    _ => {}
                }
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
