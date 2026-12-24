//! Transaction finish through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
#[derive(Default)]
struct MemoryBackend {
    open: std::cell::Cell<Option<(u64, u64)>>,
    value: std::cell::Cell<u64>,
}
impl MemoryBackend {
    fn begin(&self, id: u64) -> bool {
        if self.open.get().is_some() {
            return false;
        }
        self.open.set(Some((id, self.value.get())));
        true
    }
    fn stage(&self, x: u64) {
        let (id, current) = self.open.get().unwrap();
        self.open.set(Some((id, current.rotate_left(7) ^ x)));
    }
    fn finish(&self, id: u64, commit: bool) -> u64 {
        let Some((owner, staged)) = self.open.get() else {
            return u64::MAX;
        };
        if owner != id {
            return u64::MAX;
        }
        self.open.set(None);
        if commit {
            self.value.set(staged);
        }
        self.value.get()
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = MemoryBackend::default();
    // Resolve each method once and keep the target opaque to the optimizer.
    let begin = black_box(MemoryBackend::begin as fn(&MemoryBackend, u64) -> bool);
    let stage = black_box(MemoryBackend::stage as fn(&MemoryBackend, u64));
    let finish = black_box(MemoryBackend::finish as fn(&MemoryBackend, u64, bool) -> u64);
    assert!(begin(&service, 1));
    assert!(!begin(&service, 2));
    stage(&service, 7);
    assert_eq!(finish(&service, 2, true), u64::MAX);
    assert_eq!(finish(&service, 1, false), 0);
    assert_eq!(finish(&service, 1, true), u64::MAX);
    let preparation = start.elapsed();
    // Stage the update in a transaction and consume its token exactly once.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            assert!(begin(&service, black_box(i)));
            stage(&service, black_box(i + 1));
            let result = finish(&service, i, i % 4 != 0);
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
