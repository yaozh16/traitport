//! One case, one calling convention, one timed operation loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let plugin_a1 =
        api::load(&run.directory.join(
            "libplugin_chain_calls_four_plugins_scalar_input_c_abi_shared_library_plugin_a1.so",
        ));
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    use std::os::unix::ffi::OsStrExt;
    let directory = run.directory.as_os_str().as_bytes();
    let object = api::Object {
        state: unsafe { (plugin_a1.create)(black_box(17), directory.as_ptr(), directory.len()) },
        factory: plugin_a1,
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
