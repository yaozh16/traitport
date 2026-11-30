//! Timing and output owned by this executable; setup and warm-up are separate.
use std::{hint::black_box, time::Instant};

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
    pub depth: std::num::NonZeroU32,
    pub seed: u64,
}
impl Run {
    pub fn from_args() -> (Self, std::path::PathBuf, Option<std::path::PathBuf>) {
        let mut args = std::env::args_os().skip(1);
        let directory = args.next().expect("plugin directory").into();
        let count = args
            .next()
            .expect("iteration count")
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        let depth = args
            .next()
            .as_deref()
            .unwrap_or("4".as_ref())
            .to_str()
            .unwrap()
            .parse()
            .expect("depth must be a positive u32");
        let seed = args
            .next()
            .as_deref()
            .unwrap_or("17".as_ref())
            .to_str()
            .unwrap()
            .parse()
            .expect("seed must be a u64");
        let plugin_path = args.next().map(std::path::PathBuf::from);
        (Self { count, depth, seed }, directory, plugin_path)
    }
    pub fn measure_calls(
        &self,
        loading: (u64, u128),
        preparation: (u64, u128),
        mut call: impl FnMut(&[u64; 2]) -> u64,
    ) {
        self.measure(loading, preparation, |iterations| {
            let mut previous_result = black_box(0x1234_5678u64);
            for i in 0..iterations {
                let input = [1000 + ((previous_result ^ i) & 0xffff), 1 + (i & 15)];
                previous_result = call(&input);
            }
            previous_result
        });
    }
    fn measure(
        &self,
        loading: (u64, u128),
        preparation: (u64, u128),
        mut run: impl FnMut(u64) -> u64,
    ) {
        black_box(run(self.count.min(50_000)));
        let stamp = Stamp::now();
        let checksum = black_box(run(self.count));
        let elapsed = stamp.elapsed();
        Self::output(loading, preparation, elapsed, checksum);
    }
    pub fn output(
        loading: (u64, u128),
        preparation: (u64, u128),
        elapsed: (u64, u128),
        checksum: u64,
    ) {
        // Read peak resident memory after timing, never inside the operation loop.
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
