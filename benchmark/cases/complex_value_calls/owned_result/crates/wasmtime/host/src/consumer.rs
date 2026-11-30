//! Consume every field of this host's concrete result and release it inside the loop.
use crate::Report;
use std::hint::black_box;

fn digest(report: &Report) -> u64 {
    let mut digest = 0u64;
    let mut add = |x| {
        digest = digest.rotate_left(5).wrapping_add(x);
    };
    add(report.id);
    add(report.title.len() as u64);
    for x in report.title.bytes() {
        add(u64::from(x));
    }
    add(report.tags.len() as u64);
    for i in 0..report.tags.len() {
        let tag = &report.tags[i];
        add(tag.len() as u64);
        for x in tag.bytes() {
            add(u64::from(x));
        }
    }
    let values: &[u64] = &report.values;
    add(values.len() as u64);
    for &x in values {
        add(x);
    }
    digest
}
pub fn run(iterations: u64, mut build: impl FnMut(u64) -> Report) -> u64 {
    let mut checksum = 0u64;
    for i in 0..iterations {
        let report = black_box(build(black_box(i.wrapping_add(17))));
        checksum = checksum.rotate_left(7) ^ black_box(digest(&report));
        // Release this report before the next request, while the operation is timed.
        drop(report);
    }
    black_box(checksum)
}
