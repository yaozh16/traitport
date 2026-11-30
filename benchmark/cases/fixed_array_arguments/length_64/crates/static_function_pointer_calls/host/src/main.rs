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
    let object = plugins::create(black_box(17));
    let call = black_box(plugins::Object::call as fn(&plugins::Object, &[u64; 64]) -> u64);
    #[repr(align(64))]
    struct Inputs([[u64; 64]; 8]);
    let inputs = Box::new(Inputs(std::array::from_fn(|block| {
        std::array::from_fn(|i| ((block * 64 + i) as u64) * 7919 + 31)
    })));
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let index = previous_result as usize & 7;
            previous_result = call(&object, &inputs.0[index]) ^ previous_result.rotate_left(7) ^ i;
        }
        black_box(previous_result)
    });
}
