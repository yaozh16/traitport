//! Cache acknowledgements through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct KeyCache;
trait Cache {
    fn submit(&self, keys: &[String], id: u64) -> Option<Result<u64, u64>>;
}

impl Cache for KeyCache {
    fn submit(&self, keys: &[String], id: u64) -> Option<Result<u64, u64>> {
        let digest = keys
            .iter()
            .fold(id, |h, s| h.rotate_left(7) ^ s.as_bytes()[0] as u64);
        match id % 8 {
            0 => None,
            1 => Some(Err(digest)),
            _ => Some(Ok(digest)),
        }
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = KeyCache;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Cache>(&service);
    let keys: Vec<String> = (0..64).map(|j| format!("{j:x}-hash-{j:016x}")).collect();
    let preparation = start.elapsed();
    // Submit a borrowed prefix and consume each acknowledgement.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let n = [1, 8, 64][i as usize % 3];
            let result = match service.submit(black_box(&keys[..n]), i) {
                None => 0,
                Some(Err(code)) => !code,
                Some(Ok(h)) => h ^ n as u64,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
