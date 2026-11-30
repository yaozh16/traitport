//! One case, one calling convention, one timed operation loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct Callback(api::PluginTraitAClient);

impl api::HostCallback for Callback {
    fn invoke(&self, input: u64) -> u64 {
        self.0.call(&input.rotate_left(5)).unwrap().wrapping_add(19)
    }
}

fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let callback_caller = api::load(
        &run.directory
            .join("libhost_callback_calls_single_fidius_callback_caller.so"),
    );
    let target = api::load(
        &run.directory
            .join("libhost_callback_calls_single_fidius_callback_target.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let target_object = api::create(target, &black_box(18));
    let callback = std::sync::Arc::new(Callback(target_object));
    assert!(api::HostCallbackBinding::bind_plugin(&callback_caller, callback).unwrap());
    let object = api::create(callback_caller, &black_box(17));
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            previous_result = object.call(&(previous_result.rotate_left(7) ^ i)).unwrap();
        }
        black_box(previous_result)
    });
}
