mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
#[derive(Default)]
struct Service1 {
    index: std::cell::Cell<usize>,
}
impl Service1 {
    fn active(&self) -> usize {
        self.index.set(self.index.get().wrapping_add(1));
        (self.index.get() >> 1) & 1
    }
    fn pending(&self) -> bool {
        self.index.get() & 1 != 0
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
        for _ in 0..count {
            let result = u64::from(service.active() > 0 || service.pending());
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
