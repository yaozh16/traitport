//! Successful batch progress through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct BatchWorker;
impl BatchWorker {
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
    // Resolve each method once and keep the target opaque to the optimizer.
    let complete = black_box(BatchWorker::complete as fn(&BatchWorker, u64) -> bool);
    let preparation = start.elapsed();
    // Notify the host only after each successful completion.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = 0u64;
            let mut progress = |done: u64| result = result.rotate_left(4) ^ done;
            for j in 0..4 {
                if !complete(&service, black_box(i + j)) {
                    break;
                }
                progress(j + 1);
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
