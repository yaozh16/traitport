//! Borrowed readiness descriptor through Rust trait objects.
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
trait Readiness {
    fn descriptor(&self) -> i32;
    fn signal(&self);
    fn drain(&self) -> u64;
}

impl Readiness for SocketPair {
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
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Readiness>(&service);
    let preparation = start.elapsed();
    // Poll the borrowed descriptor before draining an available byte.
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
