//! Keep the worker alive across calls and allocate a fresh reply channel per request.
mod timing;
use std::{ffi::c_void, hint::black_box};
use timing::{Run, Stamp};

struct Instance<'a> {
    table: &'a api::Factory,
    handle: *mut c_void,
}

impl Drop for Instance<'_> {
    fn drop(&mut self) {
        // Destroy the state before unloading the library that allocated it.
        unsafe { (self.table.destroy)(self.handle) };
    }
}

impl Instance<'_> {
    fn request(&self, id: u64) -> u64 {
        unsafe { (self.table.request)(self.handle, id) }
    }
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Bind the trusted image built for this exact C contract before measuring calls.
    let image = unsafe {
        libloading::Library::new(
            run.directory
                .join("libbusiness_operations_worker_reply_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();

    let factory = unsafe { image.get::<*const api::Factory>(b"FACTORY\0") }.unwrap();
    // This table is static data in the loaded image. Drop the instance before the image.
    let table = unsafe { &**factory };

    let loading = start.elapsed();
    let start = Stamp::now();
    let service = Instance {
        table,
        handle: (table.create)(),
    };

    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = service.request(black_box(i));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
