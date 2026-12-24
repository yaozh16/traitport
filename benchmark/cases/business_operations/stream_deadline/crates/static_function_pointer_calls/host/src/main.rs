//! First and idle timeout decision through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct StreamClock;
impl StreamClock {
    fn next(&self, first: bool, elapsed: u64, event: u64) -> u64 {
        if elapsed >= if first { 10 } else { 4 } {
            if first {
                1
            } else {
                2
            }
        } else {
            match event {
                0 => 3,
                1 => 4,
                _ => 5,
            }
        }
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = StreamClock;
    // Resolve each method once and keep the target opaque to the optimizer.
    let next = black_box(StreamClock::next as fn(&StreamClock, bool, u64, u64) -> u64);
    let preparation = start.elapsed();
    // Classify the scripted event using the first or idle deadline.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = next(
                &service,
                black_box(i % 2 == 0),
                black_box(i % 13),
                black_box(i % 3),
            );
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
