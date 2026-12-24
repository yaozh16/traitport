//! Encode the ordered fields during each request and inspect the full wire data.
use abi_stable::std_types::RSlice;
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let factory = api::load(
        &run.directory
            .join("libbusiness_operations_policy_map_abi_stable_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = (factory.create())();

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
            let result = service.evaluate(RSlice::from_slice(black_box(&encoded)));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
