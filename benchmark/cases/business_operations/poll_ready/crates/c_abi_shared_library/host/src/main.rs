//! Keep both sockets in the plugin while the host polls the read descriptor.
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
    fn descriptor(&self) -> i32 {
        unsafe { (self.table.descriptor)(self.handle) }
    }
    fn signal(&self) {
        unsafe { (self.table.signal)(self.handle) }
    }
    fn drain(&self) -> u64 {
        unsafe { (self.table.drain)(self.handle) }
    }
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Bind the trusted image built for this exact C contract before measuring calls.
    let image = unsafe {
        libloading::Library::new(
            run.directory
                .join("libbusiness_operations_poll_ready_c_abi_shared_library_plugin_1.so"),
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
            if i % 2 == 1 {
                service.signal();
            }
            let mut fd = libc::pollfd {
                fd: service.descriptor(),
                events: libc::POLLIN,
                revents: 0,
            };
            // The service holds the socket until after the loop. poll only borrows this entry.
            let count = unsafe { libc::poll(&mut fd, 1, 0) };
            assert!(count >= 0);
            let result = if count == 1 {
                assert_eq!(fd.revents, libc::POLLIN);
                service.drain()
            } else {
                0
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
