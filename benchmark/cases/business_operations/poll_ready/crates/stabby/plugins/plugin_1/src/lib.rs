//! Stabby implementation of poll ready.
use api::Operation;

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
impl Operation for Service {
    extern "C" fn descriptor(&self) -> i32 {
        std::os::fd::AsRawFd::as_raw_fd(&self.rx)
    }
    extern "C" fn signal(&self) {
        std::io::Write::write_all(&mut &self.tx, &[7]).unwrap();
    }
    extern "C" fn drain(&self) -> u64 {
        let mut b = [0];
        std::io::Read::read_exact(&mut &self.rx, &mut b).unwrap();
        b[0] as u64
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
