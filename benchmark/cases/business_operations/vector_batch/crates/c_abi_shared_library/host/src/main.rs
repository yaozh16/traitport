//! Produce owned vectors and consume all float bits after checking the row count.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Bind the trusted image built for this exact C contract before measuring calls.
    let image = unsafe {
        libloading::Library::new(
            run.directory
                .join("libbusiness_operations_vector_batch_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let embed = unsafe {
        image.get::<unsafe extern "C" fn(*const api::Text, usize, u64) -> api::Matrix>(b"embed\0")
    }
    .unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    let texts: Vec<String> = (0..8).map(|j| format!("document-{j}")).collect();
    let views: Vec<_> = texts.iter().map(|s| api::Text::view(s)).collect();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let n = [1, 8][i as usize % 2];
            let width = [32, 256][(i as usize / 2) % 2];

            let selected = black_box(&views[..n]);
            // The caller owns the matrix until all of its borrowed row views are consumed.
            let matrix = unsafe { embed(selected.as_ptr(), selected.len(), black_box(width)) };
            assert_eq!(matrix.count, n);
            let mut result = i;
            let rows = unsafe { std::slice::from_raw_parts(matrix.rows, matrix.count) };
            for (text, row) in texts.iter().zip(black_box(rows)) {
                result ^= text.len() as u64;
                let values = unsafe { std::slice::from_raw_parts(row.values, row.len) };
                for value in values {
                    result = result.rotate_left(5) ^ u64::from(value.to_bits());
                }
            }
            unsafe { (matrix.release)(matrix.rows, matrix.count) };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
