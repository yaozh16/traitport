//! One case, one calling convention, one timed operation loop.
mod timing;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let _factory = unsafe {
        api::load(
            &run.directory
                .join("liblibrary_loading_open_and_bind_dyn_loader_plugin_a.so"),
        )
    };
    let loading = loading.elapsed();
    Run::output(loading, (0, 0), loading, 0);
}
