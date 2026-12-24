//! Read four overlapping index lists against one borrowed batch, returning an ordered digest per route. No queueing.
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
                .join("libbusiness_operations_route_batch_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let data: Vec<_> = (0..256u64).map(|x| x * 7919).collect();
    let routes = [0, 8, 16, 24].map(|offset| (offset..offset + 32).collect::<Vec<u32>>());
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = i;
            for ids in &routes {
                result = result.rotate_left(11)
                    ^ service.consume(
                        black_box(data.as_slice()).into(),
                        black_box(ids.as_slice()).into(),
                    );
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
