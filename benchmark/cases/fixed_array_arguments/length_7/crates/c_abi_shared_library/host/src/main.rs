//! One case, one calling convention, one timed operation loop.
#[path = "../../../../inputs.rs"]
mod inputs;
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let factory = api::load(
        &run.directory
            .join("libfixed_array_arguments_length_7_c_abi_shared_library_plugin_a.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = api::Object {
        state: unsafe { (factory.create)(black_box(17)) },
        factory,
    };
    let inputs = inputs::Inputs::new();
    let rows = inputs.rows();
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let index = previous_result as usize & 7;
            previous_result = object.call(&rows[index]) ^ previous_result.rotate_left(7) ^ i;
        }
        black_box(previous_result)
    });
}
