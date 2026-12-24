//! Atomic batch override through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
#[derive(Default)]
struct MemoryStore {
    value: std::cell::Cell<u64>,
}
trait BatchWriter {
    fn write(&self, values: &[u64], atomic: bool) -> u64;
}

impl BatchWriter for MemoryStore {
    fn write(&self, values: &[u64], atomic: bool) -> u64 {
        let mut state = self.value.get();
        for &item in values {
            if item == 0 {
                return self.value.get();
            }
            state = state.rotate_left(3) ^ item;
            if !atomic {
                self.value.set(state);
            }
        }
        self.value.set(state);
        state
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = MemoryStore::default();
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn BatchWriter>(&service);
    let preparation = start.elapsed();
    // Keep the committed state across warm-up and timed writes.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut data = [1, 2, 3, 4, 5, 6, 7, 8];
            if i % 4 >= 2 {
                data[3] = 0;
            }
            let result = service.write(black_box(&data), black_box(i % 2 == 1));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
