//! Send one message to a persistent thread, wait on a fresh reply channel. Spawn and shutdown outside timing.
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
                .join("libbusiness_operations_worker_reply_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = service.request(black_box(i));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
