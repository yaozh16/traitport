//! Begin on a persistent in-memory backend, stage a write and consume the token on commit or rollback. No durable I/O.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

use api::OperationDynMut;
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Load a trusted case-specific cdylib and check its factory signature.
    let factory = unsafe {
        api::load(
            &run.directory
                .join("libbusiness_operations_transaction_finish_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let mut service = factory();
    assert!(service.begin(1));
    assert!(!service.begin(2));
    service.stage(7);
    assert_eq!(service.finish(2, true), u64::MAX);
    assert_eq!(service.finish(1, false), 0);
    assert_eq!(service.finish(1, true), u64::MAX);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            assert!(service.begin(black_box(i)));
            service.stage(black_box(i + 1));
            let result = service.finish(i, i % 4 != 0);
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
