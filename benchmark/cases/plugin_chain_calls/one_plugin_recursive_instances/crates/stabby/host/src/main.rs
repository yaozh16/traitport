//! Build the recursive chain once and time each complete root call.
#[path = "../../../../timing.rs"]
mod timing;
use api::PluginTraitADyn;
use std::os::unix::ffi::OsStrExt;
use timing::{Run, Stamp};

fn main() {
    let (run, directory, plugin_path) = Run::from_args();
    let path = plugin_path.unwrap_or_else(|| {
        directory.join("libplugin_chain_calls_one_plugin_recursive_instances_stabby_plugin_a.so")
    });
    let loading = Stamp::now();
    let factory = api::load(&path);
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let root = api::create(
        factory,
        run.depth.get(),
        path.as_os_str().as_bytes(),
        run.seed,
    );

    run.measure_calls(loading, preparing.elapsed(), |input| root.call(input));
}
