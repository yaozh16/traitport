//! Deliver a ready marker and 64 of 64 binary rows to a synchronous visitor. Include the stopping row.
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
                .join("libbusiness_operations_scan_all_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let mut calls = 0;
    let mut stop = |_: &[u8]| {
        calls += 1;
        false
    };
    assert_eq!(service.scan(1, (&mut stop).into()), 0);
    assert_eq!(calls, 1);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut seen = 0usize;
            let mut hash = 0u64;
            let mut accept = |bytes: &[u8]| {
                if bytes.is_empty() {
                    hash = 1;
                    return true;
                }
                seen += 1;
                hash = hash.rotate_left(7) ^ u64::from_le_bytes(bytes.try_into().unwrap());
                seen < 64
            };
            let n = service.scan(black_box(i), (&mut accept).into());
            let result = hash ^ (n as u64).rotate_left(23) ^ seen as u64;
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
