//! Scan all rows through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct RowSource;
trait Scanner {
    fn scan(&self, seed: u64, visitor: &mut dyn FnMut(&[u8]) -> bool) -> usize;
}

impl Scanner for RowSource {
    fn scan(&self, seed: u64, visitor: &mut dyn FnMut(&[u8]) -> bool) -> usize {
        if !visitor(&[]) {
            return 0;
        }
        for j in 0..64 {
            let row = seed.wrapping_add(j).to_le_bytes();
            if !visitor(&row) {
                return j as usize + 1;
            }
        }
        64
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = RowSource;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Scanner>(&service);
    let mut calls = 0;
    let mut stop = |_: &[u8]| {
        calls += 1;
        false
    };
    assert_eq!(service.scan(1, &mut stop), 0);
    assert_eq!(calls, 1);
    let preparation = start.elapsed();
    // Count the rows after readiness and visit all 64 entries.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut seen = 0usize;
            let mut hash = 0u64;
            let mut accept = |bytes: &[u8]| {
                if bytes.is_empty() {
                    hash = 1;
                    return true;
                }
                seen += 1;
                hash = hash.rotate_left(7) ^ u64::from_le_bytes(bytes.try_into().unwrap());
                seen < 64
            };
            let n = service.scan(black_box(i), &mut accept);
            let result = hash ^ (n as u64).rotate_left(23) ^ seen as u64;
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
