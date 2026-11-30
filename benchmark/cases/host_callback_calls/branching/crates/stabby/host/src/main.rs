//! One case, one calling convention, one timed operation loop.
#[path = "../../../../host.rs"]
mod callback;
#[path = "../../../../../single/crates/stabby/host/src/timing.rs"]
mod timing;
use api::PluginTraitADyn;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let callback_caller = api::load_caller(
        &run.directory
            .join("libhost_callback_calls_branching_stabby_callback_caller.so"),
    );
    let target = api::load_target(
        &run.directory
            .join("libhost_callback_calls_branching_stabby_callback_target.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let targets = [18, 23].map(|seed| unsafe { target(black_box(seed)) });
    // Stabby's Call1 trait carries the host closure and owns its captured target objects.
    let route = move |input| callback::route(input, |route, input| targets[route].call(input));
    let callback: api::Callback = stabby::boxed::Box::new(route).into();
    let object = unsafe { callback_caller(black_box(17), callback) };
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            previous_result = object.call(previous_result.rotate_left(7) ^ i);
        }
        black_box(previous_result)
    });
}
