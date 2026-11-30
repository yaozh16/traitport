//! One case, one calling convention, one timed operation loop.
mod timing;
use timing::{Run, Stamp};
fn main() {
    let _run = Run::from_args();
    let loading = Stamp::now();
    let loading = loading.elapsed();
    Run::output(loading, (0, 0), loading, 0);
}
