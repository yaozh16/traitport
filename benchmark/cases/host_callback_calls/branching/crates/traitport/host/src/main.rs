//! One case, one calling convention, one timed operation loop.
#[path = "../../../../host.rs"]
mod callback;
#[path = "../../../../../single/crates/traitport/host/src/timing.rs"]
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let caller_image = unsafe {
        traitport::Library::open(
            &run.directory
                .join("libhost_callback_calls_branching_traitport_callback_caller.so"),
        )
    }
    .unwrap();
    let target_image = unsafe {
        traitport::Library::open(
            &run.directory
                .join("libhost_callback_calls_branching_traitport_callback_target.so"),
        )
    }
    .unwrap();
    let callback_caller = api::CallerModule::try_from(caller_image.module()).unwrap();
    let target = api::TargetHeapModule::try_from(target_image.module()).unwrap();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let targets = [18, 23].map(|seed| target.create(black_box(seed)));
    let target_calls = target.bind_call_array(&targets).unwrap();
    let route = move |input| callback::route(input, &target_calls);
    // The registration keeps the closure and its target objects borrowed through measurement.
    traitport::U64Callbacks::scope(|callbacks| {
        let object = callback_caller.create(black_box(17), callbacks.borrow(&route));
        let call = object.bind_call();
        let preparation = preparing.elapsed();
        run.measure(loading, preparation, |iterations| {
            let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
            for i in 0..iterations {
                previous_result = call(previous_result.rotate_left(7) ^ i);
            }
            black_box(previous_result)
        });
    });
}
