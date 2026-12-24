//! Transaction finish through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
#[derive(Default)]
struct MemoryBackend {
    open: std::cell::Cell<Option<(u64, u64)>>,
    value: std::cell::Cell<u64>,
}
trait Backend {
    fn begin(&self, id: u64) -> bool;
    fn stage(&self, x: u64);
    fn finish(&self, id: u64, commit: bool) -> u64;
}

impl Backend for MemoryBackend {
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
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Backend>(&service);
    assert!(service.begin(1));
    assert!(!service.begin(2));
    service.stage(7);
    assert_eq!(service.finish(2, true), u64::MAX);
    assert_eq!(service.finish(1, false), 0);
    assert_eq!(service.finish(1, true), u64::MAX);
    let preparation = start.elapsed();
    // Stage the update in a transaction and consume its token exactly once.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            assert!(service.begin(black_box(i)));
            service.stage(black_box(i + 1));
            let result = service.finish(i, i % 4 != 0);
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
