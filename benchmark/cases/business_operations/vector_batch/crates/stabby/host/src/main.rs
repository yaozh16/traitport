//! Produce and consume a matrix of 1 or 8 rows and 32 or 256 floats per row. Check row count before pairing. No model inference.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

use api::OperationDyn;
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Load a trusted case-specific cdylib and check its factory signature.
    let factory = unsafe {
        api::load(
            &run.directory
                .join("libbusiness_operations_vector_batch_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    let texts: Vec<stabby::string::String> =
        (0..8).map(|j| format!("document-{j}").into()).collect();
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
