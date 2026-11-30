//! One case, one calling convention, one timed operation loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let factory = api::load(
        &run.directory
            .join("librandom_object_calls_one_implementation_fidius_plugin_a.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let collection = api::create(&factory, &(black_box(17), 65_536));
    let base = collection.state_base().unwrap();
    let states: Vec<_> = (0..65_536)
        .map(|index| base + index * size_of::<u64>() as u64)
        .collect();
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let index = previous_result as usize & 65_535;
            let state = states[index];
            previous_result = collection
                .call(&state, &(previous_result.rotate_left(7) ^ i))
                .unwrap();
        }
        black_box(previous_result)
    });
}
