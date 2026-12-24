//! Produce owned vectors and consume all float bits after checking the row count.
use abi_stable::std_types::RStr;
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let factory = api::load(
        &run.directory
            .join("libbusiness_operations_vector_batch_abi_stable_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = (factory.create())();

    let texts: Vec<String> = (0..8).map(|j| format!("document-{j}")).collect();
    let texts: Vec<_> = texts.iter().map(|s| RStr::from_str(s)).collect();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let n = [1, 8][i as usize % 2];
            let width = [32, 256][(i as usize / 2) % 2];
            let rows = service.embed(black_box(&texts[..n]).into(), black_box(width));
            assert_eq!(rows.len(), n);
            let mut result = i;
            for (text, row) in texts.iter().zip(black_box(rows).iter()) {
                result ^= text.len() as u64;
                for x in row.iter() {
                    result = result.rotate_left(5) ^ x.to_bits() as u64;
                }
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
