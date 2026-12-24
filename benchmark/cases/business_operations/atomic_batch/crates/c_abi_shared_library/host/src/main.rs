//! Preserve the successful prefix unless the caller requested an atomic write.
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
    fn write(&self, values: &[u64], atomic: bool) -> u64 {
        unsafe { (self.table.write)(self.handle, values.as_ptr(), values.len(), atomic) }
    }
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Bind the trusted image built for this exact C contract before measuring calls.
    let image = unsafe {
        libloading::Library::new(
            run.directory
                .join("libbusiness_operations_atomic_batch_c_abi_shared_library_plugin_1.so"),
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
            let mut data = [1, 2, 3, 4, 5, 6, 7, 8];
            if i % 4 >= 2 {
                data[3] = 0;
            }
            let result = service.write(black_box(&data), black_box(i % 2 == 1));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
