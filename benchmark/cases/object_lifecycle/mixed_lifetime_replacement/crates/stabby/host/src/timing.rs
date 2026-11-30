//! Parse this host's run settings, read clocks and emit its sample.
use crate::constants::DEFAULT_REPLACEMENT_COUNT;
use std::{num::NonZeroUsize, time::Instant};

pub struct Stamp {
    cpu: u64,
    wall: Instant,
}
impl Stamp {
    pub fn now() -> Self {
        Self {
            wall: Instant::now(),
            cpu: Self::cpu(),
        }
    }
    fn cpu() -> u64 {
        let mut value = std::mem::MaybeUninit::uninit();
        let result =
            unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, value.as_mut_ptr()) };
        assert_eq!(result, 0);
        let value = unsafe { value.assume_init() };
        value.tv_sec as u64 * 1_000_000_000 + value.tv_nsec as u64
    }
    pub fn elapsed(&self) -> (u64, u128) {
        (Self::cpu() - self.cpu, self.wall.elapsed().as_nanos())
    }
}

pub struct Run {
    pub count: u64,
    pub replacement_count: usize,
}
impl Run {
    pub fn from_args() -> (Self, std::path::PathBuf) {
        let mut args = std::env::args_os().skip(1);
        let directory = args.next().expect("plugin directory").into();
        let count = args
            .next()
            .expect("iteration count")
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        // A positive group size keeps the host population and reported unit meaningful.
        let replacement_count = args
            .next()
            .map(|arg| {
                arg.to_str()
                    .unwrap()
                    .parse::<NonZeroUsize>()
                    .expect("positive replacement count")
                    .get()
            })
            .unwrap_or(DEFAULT_REPLACEMENT_COUNT);
        (
            Self {
                count,
                replacement_count,
            },
            directory,
        )
    }

    pub fn output(
        loading: (u64, u128),
        preparation: (u64, u128),
        elapsed: (u64, u128),
        checksum: u64,
    ) {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let rss: u64 = status
            .lines()
            .find(|line| line.starts_with("VmHWM:"))
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        println!(
            "{},{},{},{},{},{},{},{}",
            loading.0, loading.1, preparation.0, preparation.1, elapsed.0, elapsed.1, rss, checksum
        );
    }
}
