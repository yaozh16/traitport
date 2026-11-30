//! Use a permanently linked provider through the same checked public binding.
mod buffered;

use std::sync::atomic::{AtomicUsize, Ordering};

#[traitport::interface(id = "test.linked-counter", version = 1)]
trait Counter {
    fn create(seed: u64) -> Self;
    fn add(&mut self, step: u64);
    fn value(&self) -> u64;
}

#[traitport::interface(id = "test.linked-counter", version = 2)]
trait Incompatible {
    fn create(seed: u64) -> Self;
    fn add(&mut self, step: u64);
    fn value(&self) -> u64;
}

static DROPS: AtomicUsize = AtomicUsize::new(0);
struct State(u64);
impl Counter for State {
    fn create(seed: u64) -> Self {
        Self(seed)
    }
    fn add(&mut self, step: u64) {
        self.0 = self.0.wrapping_add(step);
    }
    fn value(&self) -> u64 {
        self.0
    }
}
impl Drop for State {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}
traitport::export!(buffered; CounterModule => State);

#[test]
fn linked_root_preserves_binding_state_and_origin_drop() {
    let root: traitport::Root = traitport_root_v1();
    // The linked provider's code and immutable export tables live for the entire process.
    let module = unsafe { root.module() };
    assert!(IncompatibleModule::bind(module).is_err());
    let before = DROPS.load(Ordering::Relaxed);
    {
        let mut counter = CounterModule::bind(module).unwrap().create(41);
        counter.bind_add()(1);
        assert_eq!(counter.bind_value()(), 42);
    }
    assert_eq!(DROPS.load(Ordering::Relaxed), before + 1);
}
