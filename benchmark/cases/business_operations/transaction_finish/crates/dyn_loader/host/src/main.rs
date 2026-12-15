mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let ids = [1];
    let factories: std::vec::Vec<_> = ids
        .iter()
        .map(|id| unsafe {
            api::load(&run.directory.join(format!(
                "libbusiness_operations_transaction_finish_dyn_loader_plugin_{}.so",
                id
            )))
        })
        .collect();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factories[0]();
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
