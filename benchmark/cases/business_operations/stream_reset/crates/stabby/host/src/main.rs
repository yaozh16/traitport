//! Deliver four increments, reset on retry, then deliver eight increments. Final response is separate. Isolate ordering without transport waits.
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
                .join("libbusiness_operations_stream_reset_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut visible = 0u64;
            let mut discarded = 0;
            let mut accept = |bytes: &[u8]| {
                if bytes.is_empty() {
                    discarded = visible;
                    visible = 0;
                } else {
                    visible =
                        visible.rotate_left(5) ^ u64::from_le_bytes(bytes.try_into().unwrap());
                }
                true
            };
            let last = service.stream(black_box(i), (&mut accept).into());
            let result = last ^ visible ^ discarded.rotate_left(17);
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
