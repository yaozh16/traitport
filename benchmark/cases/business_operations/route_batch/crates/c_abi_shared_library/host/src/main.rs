//! Read each ordered list of indices from the same input batch.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Bind the trusted image built for this exact C contract before measuring calls.
    let image = unsafe {
        libloading::Library::new(
            run.directory
                .join("libbusiness_operations_route_batch_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let consume = unsafe {
        image.get::<unsafe extern "C" fn(*const u64, usize, *const u32, usize) -> u64>(b"consume\0")
    }
    .unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    let data: Vec<_> = (0..256u64).map(|x| x * 7919).collect();
    let routes = [0, 8, 16, 24].map(|offset| (offset..offset + 32).collect::<Vec<u32>>());
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = i;
            for ids in &routes {
                let batch = black_box(data.as_slice());
                let route = black_box(ids.as_slice());
                // The plugin borrows both prepared buffers during this route.
                let digest =
                    unsafe { consume(batch.as_ptr(), batch.len(), route.as_ptr(), route.len()) };
                result = result.rotate_left(11) ^ digest;
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
