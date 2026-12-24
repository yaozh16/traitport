//! Indexed fan-out through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct RouteConsumer;
impl RouteConsumer {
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
    // Resolve each method once and keep the target opaque to the optimizer.
    let consume = black_box(RouteConsumer::consume as fn(&RouteConsumer, &[u64], &[u32]) -> u64);
    let data: Vec<_> = (0..256u64).map(|x| x * 7919).collect();
    let routes = [0, 8, 16, 24].map(|offset| (offset..offset + 32).collect::<Vec<u32>>());
    let preparation = start.elapsed();
    // Send the same batch to each route and fold replies in order.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = i;
            for ids in &routes {
                result =
                    result.rotate_left(11) ^ consume(&service, black_box(&data), black_box(ids));
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
