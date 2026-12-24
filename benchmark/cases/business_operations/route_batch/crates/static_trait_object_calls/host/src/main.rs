//! Indexed fan-out through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct RouteConsumer;
trait Consumer {
    fn consume(&self, data: &[u64], indices: &[u32]) -> u64;
}

impl Consumer for RouteConsumer {
    fn consume(&self, data: &[u64], indices: &[u32]) -> u64 {
        indices
            .iter()
            .fold(0u64, |a, &j| a.rotate_left(3) ^ data[j as usize])
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = RouteConsumer;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Consumer>(&service);
    let data: Vec<_> = (0..256u64).map(|x| x * 7919).collect();
    let routes = [0, 8, 16, 24].map(|offset| (offset..offset + 32).collect::<Vec<u32>>());
    let preparation = start.elapsed();
    // Send the same batch to each route and fold replies in order.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = i;
            for ids in &routes {
                result = result.rotate_left(11) ^ service.consume(black_box(&data), black_box(ids));
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
