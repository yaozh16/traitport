//! One case, one calling convention, one timed operation loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let callback_caller = api::load::<api::CallerFactory_Ref>(
        &run.directory
            .join("libhost_callback_calls_single_abi_stable_callback_caller.so"),
    );
    let target = api::load::<api::TargetFactory_Ref>(
        &run.directory
            .join("libhost_callback_calls_single_abi_stable_callback_target.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let target_object = (target.create())(black_box(18));
    // abi_stable owns and dispatches the host closure through its generated trait object.
    let route = move |input: u64| target_object.call(input.rotate_left(5)).wrapping_add(19);
    let callback = api::HostCallback_TO::from_value(route, abi_stable::sabi_trait::TD_Opaque);
    let object = (callback_caller.create())(black_box(17), callback);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            previous_result = object.call(previous_result.rotate_left(7) ^ i);
        }
        black_box(previous_result)
    });
}
