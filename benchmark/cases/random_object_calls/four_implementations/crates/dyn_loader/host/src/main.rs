//! One case, one calling convention, one timed operation loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let plugin_a1 = unsafe {
        api::load(
            &run.directory
                .join("librandom_object_calls_four_implementations_dyn_loader_plugin_a1.so"),
        )
    };
    let plugin_a2 = unsafe {
        api::load(
            &run.directory
                .join("librandom_object_calls_four_implementations_dyn_loader_plugin_a2.so"),
        )
    };
    let plugin_a3 = unsafe {
        api::load(
            &run.directory
                .join("librandom_object_calls_four_implementations_dyn_loader_plugin_a3.so"),
        )
    };
    let plugin_a4 = unsafe {
        api::load(
            &run.directory
                .join("librandom_object_calls_four_implementations_dyn_loader_plugin_a4.so"),
        )
    };
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let objects: Vec<_> = (0..65_536)
        .map(|i| match i % 4 {
            0 => plugin_a1(black_box(17 + i)),
            1 => plugin_a2(black_box(17 + i)),
            2 => plugin_a3(black_box(17 + i)),
            _ => plugin_a4(black_box(17 + i)),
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
