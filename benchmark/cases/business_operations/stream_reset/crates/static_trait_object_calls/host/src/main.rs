//! Stream retry reset through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct RetryStream;
trait Stream {
    fn stream(&self, seed: u64, visitor: &mut dyn FnMut(&[u8]) -> bool) -> u64;
}

impl Stream for RetryStream {
    fn stream(&self, seed: u64, visitor: &mut dyn FnMut(&[u8]) -> bool) -> u64 {
        // Treat both stream lengths as runtime input so the compiler cannot
        // unroll the entire retry into thirteen layout-sensitive call sites.
        let [first, retry] = std::hint::black_box([4u64, 8]);
        for j in 0..first {
            if !visitor(&(seed + j).to_le_bytes()) {
                return 0;
            }
        }
        if !visitor(&[]) {
            return 0;
        }
        for j in 0..retry {
            if !visitor(&(seed + j + 17).to_le_bytes()) {
                return 0;
            }
        }
        seed + 24
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = RetryStream;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Stream>(&service);
    let preparation = start.elapsed();
    // Reset the visible output at the retry marker and retain its digest.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut visible = 0u64;
            let mut discarded = 0;
            let mut accept = |bytes: &[u8]| {
                if bytes.is_empty() {
                    discarded = visible;
                    visible = 0;
                } else {
                    visible =
                        visible.rotate_left(5) ^ u64::from_le_bytes(bytes.try_into().unwrap());
                }
                true
            };
            let last = service.stream(black_box(i), &mut accept);
            let result = last ^ visible ^ discarded.rotate_left(17);
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
