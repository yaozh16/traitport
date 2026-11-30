//! One case, one calling convention, one timed operation loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
// The host owns this method's code and the target plugin owns the captured object.
struct HostCallback(api::Object);
impl api::PluginTraitA for HostCallback {
    fn call(&self, input: u64) -> u64 {
        self.0.call(input.rotate_left(5)).wrapping_add(19)
    }
}
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let callback_caller = unsafe {
        api::load(
            &run.directory
                .join("libhost_callback_calls_single_dyn_loader_callback_caller.so"),
        )
    };
    let target = unsafe {
        api::load(
            &run.directory
                .join("libhost_callback_calls_single_dyn_loader_callback_target.so"),
        )
    };
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let target_object = target(black_box(18), None);
    let callback = api::Object::new(HostCallback(target_object));
    let object = callback_caller(black_box(17), Some(callback));
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            previous_result = object.call(previous_result.rotate_left(7) ^ i);
        }
        black_box(previous_result)
    });
}
