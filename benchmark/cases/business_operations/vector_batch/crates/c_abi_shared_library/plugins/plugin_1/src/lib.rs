//! Produce owned vectors and consume all float bits after checking the row count.

use api::{Matrix, Row, Text};

/// # Safety
/// Text descriptors and bytes must be readable until return. The caller releases
/// the returned matrix exactly once before unloading this image.
#[no_mangle]
pub unsafe extern "C" fn embed(texts: *const Text, count: usize, width: u64) -> Matrix {
    let inputs = unsafe { std::slice::from_raw_parts(texts, count) };
    let rows: Box<[Row]> = inputs
        .iter()
        .map(|text| {
            let bytes = unsafe { std::slice::from_raw_parts(text.data, text.len) };
            let seed = bytes
                .iter()
                .fold(0u32, |seed, &byte| seed.wrapping_add(u32::from(byte)));
            let values: Box<[f32]> = (0..width).map(|j| (seed + j as u32) as f32).collect();
            Row {
                len: values.len(),
                values: Box::into_raw(values).cast(),
            }
        })
        .collect();
    Matrix {
        count: rows.len(),
        rows: Box::into_raw(rows).cast(),
        release,
    }
}

unsafe extern "C" fn release(rows: *mut Row, count: usize) {
    // Free each provider allocation in the same image that produced it.
    let rows = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(rows, count)) };
    for row in &rows {
        unsafe {
            drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(
                row.values, row.len,
            )))
        };
    }
}
