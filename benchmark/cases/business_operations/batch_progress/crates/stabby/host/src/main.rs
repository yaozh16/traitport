//! Consume up to four synchronous batch completions. Notify a mutable host callback only after success and stop on failure. Exclude async wait and inference.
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
                .join("libbusiness_operations_batch_progress_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = 0u64;
            let mut progress = |done: u64| result = result.rotate_left(4) ^ done;
            for j in 0..4 {
                if !service.complete(black_box(i + j)) {
                    break;
                }
                progress(j + 1);
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
