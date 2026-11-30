//! One case, one calling convention, one timed operation loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let plugin_a1 = api::load(
        &run.directory
            .join("librandom_object_calls_four_implementations_c_abi_shared_library_plugin_a1.so"),
    );
    let plugin_a2 = api::load(
        &run.directory
            .join("librandom_object_calls_four_implementations_c_abi_shared_library_plugin_a2.so"),
    );
    let plugin_a3 = api::load(
        &run.directory
            .join("librandom_object_calls_four_implementations_c_abi_shared_library_plugin_a3.so"),
    );
    let plugin_a4 = api::load(
        &run.directory
            .join("librandom_object_calls_four_implementations_c_abi_shared_library_plugin_a4.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let objects: Vec<_> = (0..65_536)
        .map(|i| match i % 4 {
            0 => api::Object {
                state: unsafe { (plugin_a1.create)(black_box(17 + i)) },
                factory: plugin_a1,
            },
            1 => api::Object {
                state: unsafe { (plugin_a2.create)(black_box(17 + i)) },
                factory: plugin_a2,
            },
            2 => api::Object {
                state: unsafe { (plugin_a3.create)(black_box(17 + i)) },
                factory: plugin_a3,
            },
            _ => api::Object {
                state: unsafe { (plugin_a4.create)(black_box(17 + i)) },
                factory: plugin_a4,
            },
        })
        .collect();
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let index = previous_result as usize & 65_535;
            previous_result = objects[index].call(previous_result.rotate_left(7) ^ i);
        }
        black_box(previous_result)
    });
}
