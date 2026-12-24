//! Pack a sorted map of 1, 4, 16 or 64 fields into length-prefixed bytes, then consume all bytes.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

use api::OperationDyn;
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Load a trusted case-specific cdylib and check its factory signature.
    let factory = unsafe {
        api::load(
            &run.directory
                .join("libbusiness_operations_policy_map_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let maps = [1, 4, 16, 64].map(|n| {
        (0..n)
            .map(|j| (format!("key-{j}"), "v".repeat(1 + j % 32)))
            .collect::<std::collections::BTreeMap<_, _>>()
    });
    let preparation = start.elapsed();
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
            let result = service.evaluate(black_box(encoded.as_slice()).into());
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
