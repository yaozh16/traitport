//! Keep one staged transaction and consume its token only on a matching finish.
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
    fn begin(&self, id: u64) -> bool {
        unsafe { (self.table.begin)(self.handle, id) }
    }
    fn stage(&self, x: u64) {
        unsafe { (self.table.stage)(self.handle, x) }
    }
    fn finish(&self, id: u64, commit: bool) -> u64 {
        unsafe { (self.table.finish)(self.handle, id, commit) }
    }
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Bind the trusted image built for this exact C contract before measuring calls.
    let image = unsafe {
        libloading::Library::new(
            run.directory
                .join("libbusiness_operations_transaction_finish_c_abi_shared_library_plugin_1.so"),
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

    assert!(service.begin(1));
    assert!(!service.begin(2));
    service.stage(7);
    assert_eq!(service.finish(2, true), u64::MAX);
    assert_eq!(service.finish(1, false), 0);
    assert_eq!(service.finish(1, true), u64::MAX);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            assert!(service.begin(black_box(i)));
            service.stage(black_box(i + 1));
            let result = service.finish(i, i % 4 != 0);
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
