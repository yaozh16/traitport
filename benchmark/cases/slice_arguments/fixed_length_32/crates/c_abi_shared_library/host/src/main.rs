//! One case, one calling convention, one timed operation loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let factory = api::load(
        &run.directory
            .join("libslice_arguments_fixed_length_32_c_abi_shared_library_plugin_a.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = api::Object {
        state: unsafe { (factory.create)(black_box(17)) },
        factory,
    };
    #[repr(align(64))]
    struct Inputs([u64; 256]);
    let inputs = Box::new(Inputs(std::array::from_fn(|i| i as u64 * 7919 + 31)));
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let offset = (previous_result as usize & 7) * 32;
            previous_result =
                object.call(&inputs.0[offset..offset + 32]) ^ previous_result.rotate_left(7) ^ i;
        }
        black_box(previous_result)
    });
}
