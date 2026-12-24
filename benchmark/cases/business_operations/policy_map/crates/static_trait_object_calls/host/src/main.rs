//! Policy field conversion through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct FieldPolicy;
trait Policy {
    fn evaluate(&self, fields: &[u8]) -> u64;
}

impl Policy for FieldPolicy {
    fn evaluate(&self, fields: &[u8]) -> u64 {
        fields
            .iter()
            .fold(0u64, |h, &x| h.rotate_left(5) ^ u64::from(x))
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = FieldPolicy;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Policy>(&service);
    let maps = [1, 4, 16, 64].map(|n| {
        (0..n)
            .map(|j| (format!("key-{j}"), "v".repeat(1 + j % 32)))
            .collect::<std::collections::BTreeMap<_, _>>()
    });
    let preparation = start.elapsed();
    // Pack both lengths and field contents in sorted key order on each call.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut encoded = Vec::new();
            for (k, v) in black_box(&maps[i as usize % 4]) {
                for part in [k, v] {
                    encoded.extend_from_slice(&(part.len() as u32).to_le_bytes());
                    encoded.extend_from_slice(part.as_bytes());
                }
            }
            let result = service.evaluate(black_box(&encoded));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
