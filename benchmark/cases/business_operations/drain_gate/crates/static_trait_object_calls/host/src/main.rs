//! Drain gate through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
#[derive(Default)]
struct WorkQueue {
    index: std::cell::Cell<usize>,
}
trait QueueStatus {
    fn active(&self) -> usize;
    fn pending(&self) -> bool;
}

impl QueueStatus for WorkQueue {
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
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn QueueStatus>(&service);
    let preparation = start.elapsed();
    // Short-circuit the second query while work remains active.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for _ in 0..count {
            let result = u64::from(service.active() > 0 || service.pending());
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
