//! Encode the ordered fields during each request and inspect the full wire data.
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
                .join("libbusiness_operations_policy_map_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let evaluate =
        unsafe { image.get::<unsafe extern "C" fn(*const u8, usize) -> u64>(b"evaluate\0") }
            .unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    let maps = [1, 4, 16, 64].map(|n| {
        (0..n)
            .map(|j| (format!("key-{j}"), "v".repeat(1 + j % 32)))
            .collect::<std::collections::BTreeMap<_, _>>()
    });
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut encoded = Vec::new();
            for (k, v) in black_box(&maps[i as usize % 4]) {
                for part in [k, v] {
                    encoded.extend_from_slice(&(part.len() as u32).to_le_bytes());
                    encoded.extend_from_slice(part.as_bytes());
                }
            }
            let wire = black_box(encoded.as_slice());
            // Retain the per-call encoding until the plugin finishes reading it.
            let result = unsafe { evaluate(wire.as_ptr(), wire.len()) };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
