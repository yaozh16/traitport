//! Submit 1, 8 or 64 hash strings and fold accepted, rejected or missing acknowledgements into completed counts. No network.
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
                .join("libbusiness_operations_cache_ack_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let keys: Vec<stabby::string::String> = (0..64)
        .map(|j| format!("{j:x}-hash-{j:016x}").into())
        .collect();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let n = [1, 8, 64][i as usize % 3];
            let result = match service.submit(black_box(&keys[..n]).into(), i) {
                api::Ack::Missing => 0,
                api::Ack::Rejected(code) => !code,
                api::Ack::Accepted(h) => h ^ n as u64,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
