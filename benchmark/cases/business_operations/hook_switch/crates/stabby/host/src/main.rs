//! Apply a pre-hook. One in eight calls is denied, one rewritten and the rest pass unchanged. Consume the decision in the host.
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
                .join("libbusiness_operations_hook_switch_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = match service.before(black_box(i)) {
                api::Decision::Rewrite(v) => v.rotate_left(3),
                api::Decision::Pass => i.rotate_left(3),
                api::Decision::Deny(code) => !code,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
