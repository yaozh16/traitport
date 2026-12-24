//! Poll a plugin-owned Unix socket with zero timeout, alternating idle and ready. Include one byte write and drain on ready iterations. Keep the instance alive throughout.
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
                .join("libbusiness_operations_poll_ready_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            if i % 2 == 1 {
                service.signal();
            }
            let mut fd = libc::pollfd {
                fd: service.descriptor(),
                events: libc::POLLIN,
                revents: 0,
            };
            // The service holds the socket until after the loop. poll only borrows this entry.
            let count = unsafe { libc::poll(&mut fd, 1, 0) };
            assert!(count >= 0);
            let result = if count == 1 {
                assert_eq!(fd.revents, libc::POLLIN);
                service.drain()
            } else {
                0
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
