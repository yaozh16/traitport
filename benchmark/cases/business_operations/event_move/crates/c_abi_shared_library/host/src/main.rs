//! Transfer ownership of the payload even when the operation rejects it.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

unsafe extern "C" fn release(data: *mut u8, len: usize) {
    // The provider has finished using the boxed slice and returns ownership once.
    unsafe { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(data, len))) };
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Bind the trusted image built for this exact C contract before measuring calls.
    let image = unsafe {
        libloading::Library::new(
            run.directory
                .join("libbusiness_operations_event_move_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let append =
        unsafe { image.get::<unsafe extern "C" fn(api::Event) -> api::Receipt>(b"append\0") }
            .unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let payload: Box<[u8]> = (0..[8, 32, 128, 512][i as usize % 4])
                .map(|j| (i + j) as u8)
                .collect();
            let event = api::Event {
                id: i,
                len: payload.len(),
                data: Box::into_raw(payload).cast(),
                release,
            };
            // The caller must not touch the payload after transferring ownership.
            let receipt = unsafe { append(black_box(event)) };
            let result = if receipt.accepted {
                receipt.value
            } else {
                !receipt.value
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
