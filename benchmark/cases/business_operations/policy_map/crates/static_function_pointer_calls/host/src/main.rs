//! Policy field conversion through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct FieldPolicy;
impl FieldPolicy {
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
    // Resolve each method once and keep the target opaque to the optimizer.
    let evaluate = black_box(FieldPolicy::evaluate as fn(&FieldPolicy, &[u8]) -> u64);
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
            let result = evaluate(&service, black_box(&encoded));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
