//! Build and move one event with 8, 32, 128 or 512 bytes. Reject every eighth event with its ID.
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
                .join("libbusiness_operations_event_move_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let event = api::Event {
                id: i,
                bytes: (0..[8, 32, 128, 512][i as usize % 4])
                    .map(|j| (i + j) as u8)
                    .collect(),
            };
            let result = match service.append(black_box(event)) {
                api::Receipt::Appended(n) => n,
                api::Receipt::Rejected(id) => !id,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
