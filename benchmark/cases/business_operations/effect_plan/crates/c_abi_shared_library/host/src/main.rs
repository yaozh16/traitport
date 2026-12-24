//! Preserve failed positions while classifying all eight calls.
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
                .join("libbusiness_operations_effect_plan_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let classify = unsafe { image.get::<extern "C" fn(u64) -> u64>(b"classify\0") }.unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = 0u64;
            for j in 0..8 {
                match classify(black_box(i + j)) {
                    2 => result |= 2 << j,
                    1 => result |= 1,
                    _ => {}
                }
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
