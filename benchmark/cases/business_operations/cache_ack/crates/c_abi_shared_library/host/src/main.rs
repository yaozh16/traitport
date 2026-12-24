//! Distinguish an absent acknowledgement from acceptance and rejection.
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
                .join("libbusiness_operations_cache_ack_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let submit = unsafe {
        image.get::<unsafe extern "C" fn(*const api::Text, usize, u64) -> api::Ack>(b"submit\0")
    }
    .unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    let keys: Vec<String> = (0..64).map(|j| format!("{j:x}-hash-{j:016x}")).collect();
    let views: Vec<_> = keys.iter().map(|s| api::Text::view(s)).collect();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let n = [1, 8, 64][i as usize % 3];

            // Both the descriptors and backing keys remain live for submit.
            let selected = black_box(&views[..n]);
            let ack = unsafe { submit(selected.as_ptr(), selected.len(), i) };
            let result = match ack.status {
                api::Status::Missing => 0,
                api::Status::Rejected => !ack.digest,
                api::Status::Accepted => ack.digest ^ n as u64,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
