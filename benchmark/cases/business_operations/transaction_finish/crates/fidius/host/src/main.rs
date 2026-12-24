//! Begin on a persistent in-memory backend, stage a write and consume the token on commit or rollback. No durable I/O.

mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let plugin = api::load(
        &run.directory
            .join("libbusiness_operations_transaction_finish_fidius_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();

    let service = api::create(plugin);
    assert!(service.begin(&1).unwrap());
    assert!(!service.begin(&2).unwrap());
    service.stage(&7).unwrap();
    assert_eq!(service.finish(&2, &true).unwrap(), u64::MAX);
    assert_eq!(service.finish(&1, &false).unwrap(), 0);
    assert_eq!(service.finish(&1, &true).unwrap(), u64::MAX);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            assert!(service.begin(&black_box(i)).unwrap());
            service.stage(&black_box(i + 1)).unwrap();
            let result = service.finish(&i, &(i % 4 != 0)).unwrap();
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
