//! One case, one calling convention, one timed operation loop.
mod constants;
mod timing;
mod workload;
use std::hint::black_box;
use timing::{Run, Stamp};
use workload::Objects;
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let factory = unsafe {
        api::load(
            &directory
                .join("libobject_lifecycle_mixed_lifetime_replacement_dyn_loader_plugin_a.so"),
        )
    };
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let mut objects = Objects::new(factory, run.replacement_count);
    let mut preparation = preparing.elapsed();
    black_box(objects.execute(factory, run.count.min(constants::WARMUP_LIMIT)));
    // Rebuild initial objects after warm-up, outside the operation timer.
    let restoring = Stamp::now();
    objects.destroy();
    let mut objects = Objects::new(factory, run.replacement_count);
    let restored = restoring.elapsed();
    preparation.0 += restored.0;
    preparation.1 += restored.1;
    let stamp = Stamp::now();
    let checksum = black_box(objects.execute(factory, run.count));
    let elapsed = stamp.elapsed();
    Run::output(loading, preparation, elapsed, checksum);
    objects.destroy();
}
