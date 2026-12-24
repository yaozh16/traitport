//! Allow, deny or rewrite the input before the host consumes it.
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
                .join("libbusiness_operations_hook_switch_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let before = unsafe { image.get::<extern "C" fn(u64) -> api::Decision>(b"before\0") }.unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let decision = before(black_box(i));
            let result = match decision.action {
                api::Action::Allow => i.rotate_left(3),
                api::Action::Rewrite => decision.value.rotate_left(3),
                api::Action::Deny => !decision.value,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
