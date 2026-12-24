//! Read active count and consult pending only on zero. The second query sees both empty and pending queues.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

use api::{OperationDyn, OperationDynMut};
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Load a trusted case-specific cdylib and check its factory signature.
    let factory = unsafe {
        api::load(
            &run.directory
                .join("libbusiness_operations_drain_gate_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let mut service = factory();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for _ in 0..count {
            let result = u64::from(service.active() > 0 || service.pending());
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
