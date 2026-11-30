//! One case, one calling convention, one timed operation loop.
#[path = "../../../../host.rs"]
mod callback;
#[path = "../../../../../single/crates/c_abi_shared_library/host/src/timing.rs"]
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
// The boxed closure stays at one address until the callback_caller object is dropped.
fn callback_binding<F: Fn(u64) -> u64>(call: &F) -> (u64, u64) {
    unsafe extern "C" fn host_callback<F: Fn(u64) -> u64>(context: u64, input: u64) -> u64 {
        let target = unsafe { &*(context as usize as *const F) };
        target(input)
    }
    (
        call as *const F as usize as u64,
        host_callback::<F> as *const () as usize as u64,
    )
}
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let callback_caller = api::load(
        &run.directory
            .join("libhost_callback_calls_branching_c_abi_shared_library_callback_caller.so"),
    );
    let target = api::load(
        &run.directory
            .join("libhost_callback_calls_branching_c_abi_shared_library_callback_target.so"),
    );
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let targets = [18, 23].map(|seed| api::Object {
        state: unsafe { (target.create)(black_box(seed), 0, 0) },
        factory: target,
    });
    let target_call =
        Box::new(|input| callback::route(input, |route, input| targets[route].call(input)));
    let (context, callback) = callback_binding(&*target_call);
    let object = api::Object {
        state: unsafe { (callback_caller.create)(black_box(17), context, callback) },
        factory: callback_caller,
    };
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            previous_result = object.call(previous_result.rotate_left(7) ^ i);
        }
        black_box(previous_result)
    });
}
