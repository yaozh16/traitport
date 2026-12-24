//! Batch scheduling decision through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct EffectClassifier;
impl EffectClassifier {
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
    // Resolve each method once and keep the target opaque to the optimizer.
    let classify = black_box(EffectClassifier::classify as fn(&EffectClassifier, u64) -> u64);
    let preparation = start.elapsed();
    // Preserve the source slot of each failed call in the plan.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = 0u64;
            for j in 0..8 {
                match classify(&service, black_box(i + j)) {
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
