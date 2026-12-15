mod timing;
use api::*;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let ids = [1];
    let images: std::vec::Vec<_> = ids
        .iter()
        .map(|id| unsafe {
            traitport::Library::open(run.directory.join(format!(
                "libbusiness_operations_poll_ready_traitport_plugin_{}.so",
                id
            )))
            .unwrap()
        })
        .collect();
    let factories: std::vec::Vec<_> = images
        .iter()
        .map(|image| OperationModule::bind(image.module()).unwrap())
        .collect();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factories[0].create();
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
