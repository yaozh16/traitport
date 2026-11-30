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
        (Self { count }, directory)
    }
    pub fn measure(
        &self,
        loading: (u64, u128),
        mut preparation: (u64, u128),
        inputs: &mut crate::inputs::Inputs,
        mut apply: impl FnMut(&mut [u64]),
    ) {
        black_box(inputs.run(self.count.min(50_000), &mut apply));
        // Restore business state after warm-up and before starting the main timer.
        let reset = Stamp::now();
        inputs.reset();
        black_box(&mut *inputs);
        let reset = reset.elapsed();
        preparation.0 += reset.0;
        preparation.1 += reset.1;
        let stamp = Stamp::now();
        let checksum = inputs.run(self.count, &mut apply);
        let elapsed = stamp.elapsed();
        inputs.verify(self.count);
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
