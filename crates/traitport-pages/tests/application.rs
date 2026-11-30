//! Allocate in worker threads and return growing Rust collections to their caller.
#![cfg(target_os = "linux")]
use traitport_pages::HugePageAllocator;
use std::thread;

const GRANULE: usize = 64 * 1024;
#[global_allocator]
static ALLOCATOR: HugePageAllocator = HugePageAllocator::new(GRANULE);

#[test]
fn vectors_cross_the_threshold_and_drop_in_another_thread() {
    let workers: Vec<_> = (1..=4)
        .map(|seed| {
            thread::spawn(move || {
                let mut values = vec![seed; GRANULE / 2];
                values.resize(2 * GRANULE + 1, seed + 1);
                values
            })
        })
        .collect();
    for (n, worker) in workers.into_iter().enumerate() {
        let mut values: Vec<u8> = worker.join().unwrap();
        assert_eq!(values.as_ptr().addr() % GRANULE, 0);
        assert_eq!(values[GRANULE / 2 - 1], n as u8 + 1);
        assert_eq!(values[2 * GRANULE], n as u8 + 2);
        values.truncate(31);
        values.shrink_to_fit();
        assert!(values.iter().all(|&v| v == n as u8 + 1));
    }
}
