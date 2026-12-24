//! Successful batch progress through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct BatchWorker;
trait Completion {
    fn complete(&self, id: u64) -> bool;
}

impl Completion for BatchWorker {
    fn complete(&self, id: u64) -> bool {
        id % 8 != 3
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = BatchWorker;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Completion>(&service);
    let preparation = start.elapsed();
    // Notify the host only after each successful completion.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = 0u64;
            let mut progress = |done: u64| result = result.rotate_left(4) ^ done;
            for j in 0..4 {
                if !service.complete(black_box(i + j)) {
                    break;
                }
                progress(j + 1);
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
