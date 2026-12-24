//! Borrowed readiness descriptor through Rust function pointers.
mod timing;
use std::hint::black_box;
use std::os::unix::net::UnixStream;
use timing::{Run, Stamp};
struct SocketPair {
    rx: UnixStream,
    tx: UnixStream,
}
impl Default for SocketPair {
    fn default() -> Self {
        let (rx, tx) = UnixStream::pair().unwrap();
        Self { rx, tx }
    }
}
impl SocketPair {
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

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = SocketPair::default();
    // Resolve each method once and keep the target opaque to the optimizer.
    let descriptor = black_box(SocketPair::descriptor as fn(&SocketPair) -> i32);
    let signal = black_box(SocketPair::signal as fn(&SocketPair));
    let drain = black_box(SocketPair::drain as fn(&SocketPair) -> u64);
    let preparation = start.elapsed();
    // Poll the borrowed descriptor before draining an available byte.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            if i % 2 == 1 {
                signal(&service);
            }
            let mut fd = libc::pollfd {
                fd: descriptor(&service),
                events: libc::POLLIN,
                revents: 0,
            };
            // The service holds the socket until after the loop. poll only borrows this entry.
            let count = unsafe { libc::poll(&mut fd, 1, 0) };
            assert!(count >= 0);
            let result = if count == 1 {
                assert_eq!(fd.revents, libc::POLLIN);
                drain(&service)
            } else {
                0
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
