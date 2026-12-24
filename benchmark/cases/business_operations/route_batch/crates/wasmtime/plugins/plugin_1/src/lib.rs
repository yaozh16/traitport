//! Read one route from a prepared batch in guest linear memory.
#[repr(C)]
pub struct Batch {
    data: [u64; 256],
    indices: [u32; 32],
}
#[no_mangle]
pub extern "C" fn allocate() -> *mut Batch {
    Box::into_raw(Box::new(Batch {
        data: [0; 256],
        indices: [0; 32],
    }))
}

// Only the host writes this buffer, between calls to consume.
#[no_mangle]
pub unsafe extern "C" fn consume(batch: *const Batch) -> u64 {
    let batch = unsafe { &*batch };
    batch.indices.iter().fold(0u64, |h, &index| {
        h.rotate_left(3) ^ batch.data[index as usize]
    })
}
#[no_mangle]
pub unsafe extern "C" fn release(batch: *mut Batch) {
    drop(unsafe { Box::from_raw(batch) });
}
