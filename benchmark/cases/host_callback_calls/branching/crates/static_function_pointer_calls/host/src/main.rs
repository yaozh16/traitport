//! One case, one calling convention, one timed operation loop.
#[path = "../../../../host.rs"]
mod callback;
#[path = "../../../../../single/crates/static_function_pointer_calls/host/src/timing.rs"]
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
mod plugins;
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
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let targets = [18, 23].map(|seed| plugins::create_target(black_box(seed)));
    let target_function =
        black_box(plugins::CallbackTarget::call as fn(&plugins::CallbackTarget, u64) -> u64);
    let target_call = Box::new(|input| {
        callback::route(input, |route, input| {
            target_function(&targets[route], input)
        })
    });
    let (context, callback) = callback_binding(&*target_call);
    let object = plugins::create(black_box(17), context, callback);
    let call = black_box(plugins::Object::call as fn(&plugins::Object, u64) -> u64);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            previous_result = call(&object, previous_result.rotate_left(7) ^ i);
        }
        black_box(previous_result)
    });
}
