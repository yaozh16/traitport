//! Advance progress only for successful completions.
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
                .join("libbusiness_operations_batch_progress_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let complete = unsafe { image.get::<extern "C" fn(u64) -> bool>(b"complete\0") }.unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = 0u64;
            let mut progress = |done: u64| result = result.rotate_left(4) ^ done;
            for j in 0..4 {
                if !complete(black_box(i + j)) {
                    break;
                }
                progress(j + 1);
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
