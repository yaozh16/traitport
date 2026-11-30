//! One case, one calling convention, one timed operation loop.
#[path = "../../../../inputs.rs"]
mod inputs;
#[path = "../../../../timing.rs"]
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let (run, path) = Run::from_args();
    let loading = Stamp::now();
    let plugin_a1 =
        api::load(&path.join(
            "libplugin_chain_calls_four_plugins_packed_input_c_abi_shared_library_plugin_a1.so",
        ));
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    use std::os::unix::ffi::OsStrExt;
    let directory = path.as_os_str().as_bytes();
    let object = api::Object {
        state: unsafe { (plugin_a1.create)(black_box(17), directory.as_ptr(), directory.len()) },
        factory: plugin_a1,
    };
    let inputs = inputs::samples(black_box(17));
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        inputs::call_batch(&inputs, iterations, |input| object.call(input))
    });
}
