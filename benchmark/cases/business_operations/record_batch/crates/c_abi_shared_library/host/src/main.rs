//! Read every path in the selected prefix of prepared records.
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
                .join("libbusiness_operations_record_batch_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let inspect = unsafe {
        image.get::<unsafe extern "C" fn(*const api::Record, usize) -> u64>(b"inspect\0")
    }
    .unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    // Each descriptor borrows the prepared storage until after the timed runs.
    let paths: Vec<Vec<String>> = (0..64)
        .map(|id| (0..1 + id % 4).map(|k| format!("path/{id}/{k}")).collect())
        .collect();
    let views: Vec<Vec<_>> = paths
        .iter()
        .map(|row| row.iter().map(|s| api::Text::view(s)).collect())
        .collect();
    let records: Vec<_> = views
        .iter()
        .enumerate()
        .map(|(id, row)| api::Record {
            id: id as u64,
            paths: row.as_ptr(),
            len: row.len(),
        })
        .collect();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let selected = black_box(&records[..[1, 4, 16, 64][i as usize % 4]]);
            let result = unsafe { inspect(selected.as_ptr(), selected.len()) };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
