use api::*;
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
    fn create() -> Self {
        Self::default()
    }
    fn descriptor(&self) -> i32 {
        std::os::fd::AsRawFd::as_raw_fd(&self.rx)
    }
    fn signal(&self) {
        std::io::Write::write_all(&mut &self.tx, &[7]).unwrap();
    }
    fn drain(&self) -> u64 {
        let mut b = [0];
        std::io::Read::read_exact(&mut &self.rx, &mut b).unwrap();
        b[0] as u64
    }
}
traitport::export!(api::OperationModule => Service);
