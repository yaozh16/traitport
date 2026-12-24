//! Stop producing rows as soon as the visitor declines another delivery.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let factory = api::load(
        &run.directory
            .join("libbusiness_operations_scan_stop_abi_stable_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = (factory.create())();

    let mut calls = 0;
    let mut stop = |_: &[u8]| {
        calls += 1;
        false
    };
    assert_eq!(
        service.scan(
            1,
            api::Visitor_TO::from_ptr(&mut stop, abi_stable::sabi_trait::TD_Opaque)
        ),
        0
    );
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
                seen < 7
            };
            let n = service.scan(
                black_box(i),
                api::Visitor_TO::from_ptr(&mut accept, abi_stable::sabi_trait::TD_Opaque),
            );
            let result = hash ^ (n as u64).rotate_left(23) ^ seen as u64;
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
