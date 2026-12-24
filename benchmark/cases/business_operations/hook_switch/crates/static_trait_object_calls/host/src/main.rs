//! Hook decision through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct RequestHook;
trait Hook {
    fn before(&self, value: u64) -> Result<Option<u64>, u64>;
}

impl Hook for RequestHook {
    fn before(&self, value: u64) -> Result<Option<u64>, u64> {
        match value % 8 {
            0 => Err(value),
            1 => Ok(Some(value ^ 71)),
            _ => Ok(None),
        }
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = RequestHook;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Hook>(&service);
    let preparation = start.elapsed();
    // Consume the rejection, rewrite or unchanged request in the caller.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = match service.before(black_box(i)) {
                Ok(v) => v.unwrap_or(i).rotate_left(3),
                Err(code) => !code,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
