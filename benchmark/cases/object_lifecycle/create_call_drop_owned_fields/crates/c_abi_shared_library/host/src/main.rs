//! One case, one calling convention, one timed operation loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let factory = api::load(&run.directory.join(
        "libobject_lifecycle_create_call_drop_owned_fields_c_abi_shared_library_plugin_a.so",
    ));
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let object = black_box(api::Object {
                state: unsafe { (factory.create)(previous_result & 255) },
                factory,
            });
            let result = object.call(previous_result.rotate_left(7) ^ i);
            drop(object);
            previous_result = result;
        }
        black_box(previous_result)
    });
}
