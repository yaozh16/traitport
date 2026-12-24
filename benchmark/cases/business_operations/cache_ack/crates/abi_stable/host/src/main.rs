//! Distinguish an absent acknowledgement from acceptance and rejection.
use abi_stable::std_types::{RErr, RNone, ROk, RSome, RStr};
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let factory = api::load(
        &run.directory
            .join("libbusiness_operations_cache_ack_abi_stable_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = (factory.create())();

    let keys: Vec<String> = (0..64).map(|j| format!("{j:x}-hash-{j:016x}")).collect();
    let keys: Vec<_> = keys.iter().map(|s| RStr::from_str(s)).collect();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let n = [1, 8, 64][i as usize % 3];
            let result = match service.submit(black_box(&keys[..n]).into(), i) {
                RNone => 0,
                RSome(RErr(code)) => !code,
                RSome(ROk(h)) => h ^ n as u64,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
