//! One case, one calling convention, one timed operation loop.
mod constants;
mod timing;
mod workload;
use std::hint::black_box;
use timing::{Run, Stamp};
use workload::Objects;
mod plugins;
fn main() {
    let (run, _directory) = Run::from_args();
    let loading = Stamp::now();
    let loading = loading.elapsed();
    let call = black_box(plugins::Object::call as fn(&plugins::Object, u64) -> u64);
    let preparing = Stamp::now();
    let mut objects = Objects::new(run.replacement_count);
    let mut preparation = preparing.elapsed();
    black_box(objects.execute(run.count.min(constants::WARMUP_LIMIT), call));
    // Rebuild initial objects after warm-up, outside the operation timer.
    let restoring = Stamp::now();
    objects.destroy();
    let mut objects = Objects::new(run.replacement_count);
    let restored = restoring.elapsed();
    preparation.0 += restored.0;
    preparation.1 += restored.1;
    let stamp = Stamp::now();
    let checksum = black_box(objects.execute(run.count, call));
    let elapsed = stamp.elapsed();
    Run::output(loading, preparation, elapsed, checksum);
    objects.destroy();
}
