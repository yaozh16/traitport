//! Compare a prefix-preserving write and an atomic override on eight in-memory updates. Alternate success and failure at the fourth item. No durable I/O.

mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let plugin = api::load(
        &run.directory
            .join("libbusiness_operations_atomic_batch_fidius_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();

    let service = api::create(plugin);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut data = [1, 2, 3, 4, 5, 6, 7, 8];
            if i % 4 >= 2 {
                data[3] = 0;
            }
            let result = service
                .write(black_box(&data), &black_box(i % 2 == 1))
                .unwrap();
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
