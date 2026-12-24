//! Classify the scripted event using the first or idle deadline.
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
                .join("libbusiness_operations_stream_deadline_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let next = unsafe { image.get::<extern "C" fn(bool, u64, u64) -> u64>(b"next\0") }.unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = next(black_box(i % 2 == 0), black_box(i % 13), black_box(i % 3));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
