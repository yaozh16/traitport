//! Each call advances plugin state so the host can detect skipped or repeated calls.
use dispatch_api::Step;
use std::cell::Cell;

struct Counter(Cell<u64>);

impl Step for Counter {
    fn create() -> Self {
        Self(Cell::new(0))
    }

    fn apply(&self, input: u64) -> u64 {
        let count = self.0.get() + 1;
        self.0.set(count);
        input.wrapping_add(count)
    }
}

traitport::export!(heap; dispatch_api::StepModule => Counter);
