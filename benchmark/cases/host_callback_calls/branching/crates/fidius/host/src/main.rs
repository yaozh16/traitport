//! One case, one calling convention, one timed operation loop.
#[path = "../../../../host.rs"]
mod callback;
#[path = "../../../../../single/crates/fidius/host/src/timing.rs"]
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct Callback([api::PluginTraitAClient; 2]);

impl api::HostCallback for Callback {
    fn invoke(&self, input: u64) -> u64 {
        callback::route(input, |route, input| self.0[route].call(&input).unwrap())
    }
}

fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let callback_caller = api::load(
        &run.directory
            .join("libhost_callback_calls_branching_fidius_callback_caller.so"),
    );
    let target_path = run
        .directory
        .join("libhost_callback_calls_branching_fidius_callback_target.so");
    // Fidius consumes one loaded descriptor for each configured instance.
    let targets = [api::load(&target_path), api::load(&target_path)];
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let [first, second] = targets;
    let targets = [
        api::create(first, &black_box(18)),
        api::create(second, &black_box(23)),
    ];
    let callback = std::sync::Arc::new(Callback(targets));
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
