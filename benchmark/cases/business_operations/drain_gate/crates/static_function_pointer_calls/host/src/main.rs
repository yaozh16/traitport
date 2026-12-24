//! Drain gate through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
#[derive(Default)]
struct WorkQueue {
    index: std::cell::Cell<usize>,
}
impl WorkQueue {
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
    let service = WorkQueue::default();
    // Resolve each method once and keep the target opaque to the optimizer.
    let active = black_box(WorkQueue::active as fn(&WorkQueue) -> usize);
    let pending = black_box(WorkQueue::pending as fn(&WorkQueue) -> bool);
    let preparation = start.elapsed();
    // Short-circuit the second query while work remains active.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for _ in 0..count {
            let result = u64::from(active(&service) > 0 || pending(&service));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
