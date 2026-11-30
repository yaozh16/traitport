//! One case, one calling convention, one timed operation loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
mod plugins;
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let call = black_box(plugins::Object::call as fn(&plugins::Object, u64) -> u64);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let object = black_box(plugins::create(previous_result & 255));
            let result = call(&object, previous_result.rotate_left(7) ^ i);
            drop(object);
            previous_result = result;
        }
        black_box(previous_result)
    });
}
