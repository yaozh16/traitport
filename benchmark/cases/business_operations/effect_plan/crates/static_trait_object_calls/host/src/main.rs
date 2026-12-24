//! Batch scheduling decision through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct EffectClassifier;
trait Classifier {
    fn classify(&self, id: u64) -> u64;
}

impl Classifier for EffectClassifier {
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
    let service = EffectClassifier;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Classifier>(&service);
    let preparation = start.elapsed();
    // Preserve the source slot of each failed call in the plan.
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
