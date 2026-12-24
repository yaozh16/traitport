//! Keep both sockets in the plugin while the host polls the read descriptor.
use std::ffi::c_void;
use std::os::unix::net::UnixStream;
struct Service {
    rx: UnixStream,
    tx: UnixStream,
}

impl Default for Service {
    fn default() -> Self {
        let (rx, tx) = UnixStream::pair().unwrap();
        Self { rx, tx }
    }
}

extern "C" fn create() -> *mut c_void {
    Box::into_raw(Box::new(Service::default())).cast()
}

unsafe extern "C" fn destroy(handle: *mut c_void) {
    // Only this image recovers the allocation created by its factory.
    unsafe { drop(Box::from_raw(handle.cast::<Service>())) };
}

// Each entry borrows the handle until it returns. Calls are serialized by the host.
unsafe extern "C" fn descriptor(handle: *mut c_void) -> i32 {
    let service = unsafe { &*handle.cast::<Service>() };

    std::os::fd::AsRawFd::as_raw_fd(&service.rx)
}

unsafe extern "C" fn signal(handle: *mut c_void) {
    let service = unsafe { &*handle.cast::<Service>() };

    std::io::Write::write_all(&mut &service.tx, &[7]).unwrap();
}

unsafe extern "C" fn drain(handle: *mut c_void) -> u64 {
    let service = unsafe { &*handle.cast::<Service>() };

    let mut b = [0];
    std::io::Read::read_exact(&mut &service.rx, &mut b).unwrap();
    b[0] as u64
}

#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    destroy,
    descriptor,
    signal,
    drain,
};
