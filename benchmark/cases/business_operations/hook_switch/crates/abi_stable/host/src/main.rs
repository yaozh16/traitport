//! Allow, deny or rewrite the input before the host consumes it.
use abi_stable::std_types::{RErr, ROk};
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let factory = api::load(
        &run.directory
            .join("libbusiness_operations_hook_switch_abi_stable_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = (factory.create())();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = match service.before(black_box(i)) {
                ROk(v) => v.unwrap_or(i).rotate_left(3),
                RErr(code) => !code,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
