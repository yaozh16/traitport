use std::sync::atomic::{AtomicUsize, Ordering};

#[traitport::interface(id = "test.cycle", version = 1)]
trait Counter {
    fn create(value: u64) -> Self;
    fn read(&self) -> u64;
    fn add(&mut self, n: u64);
}

struct Value<const WORDS: usize>([u64; WORDS]);
static DROPS: AtomicUsize = AtomicUsize::new(0);

impl<const WORDS: usize> Counter for Value<WORDS> {
    fn create(value: u64) -> Self {
        Self([value; WORDS])
    }
    fn read(&self) -> u64 {
        self.0[WORDS - 1] + WORDS as u64
    }
    fn add(&mut self, n: u64) {
        self.0[WORDS - 1] += n;
    }
}

impl<const WORDS: usize> Drop for Value<WORDS> {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn exact_repeating_origins_guard_shared_and_mutable_random_access() {
    static SMALL: [traitport::__private::Export; 1] = [CounterModule::export_buffered::<Value<1>>()];
    static LARGE: [traitport::__private::Export; 1] = [CounterModule::export_buffered::<Value<5>>()];
    let roots = [traitport::Root::new(&SMALL), traitport::Root::new(&LARGE)];
    let [a, b] = roots.each_ref().map(|root| {
        // Both directories point to static tables in this executable.
        CounterBufferedModule::<1>::try_from(unsafe { root.module() }).unwrap()
    });
    let mut rows = CounterTaggedCollection::<1, u16>::with_capacity(0);
    assert!(CounterCyclicDispatch::read(&rows, []).is_none());
    assert!(CounterCyclicDispatch::read(&rows, [a]).is_some());
    let cycle = [b, a, b];
    for i in 0..8 {
        assert!(rows
            .try_push(cycle[i % cycle.len()].create(i as u64))
            .is_ok());
        if i == 0 {
            let read = CounterCyclicDispatch::read(&rows, cycle).unwrap();
            assert_eq!(read(0), 5);
        }
    }
    {
        let read = CounterCyclicDispatch::read(&rows, traitport::origins![b, a, b]).unwrap();
        assert_eq!(read(7), 8);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read(8))).is_err());
    }
    assert!(CounterCyclicDispatch::read(&rows, [b]).is_none());
    assert!(CounterCyclicDispatch::read(&rows, []).is_none());
    assert!(CounterCyclicDispatch::read(&rows, [a, b, b]).is_none());
    {
        let mut add = CounterCyclicDispatch::add(&mut rows, cycle.to_vec()).unwrap();
        add(6, 50);
        add(1, 70);
    }
    {
        let read = CounterCyclicDispatch::read(&rows, cycle.as_slice()).unwrap();
        for i in (0..8).rev() {
            assert_eq!(read(i), rows.read(i));
        }
        assert_eq!((read(6), read(1)), (61, 72));
    }
    // The first eight rows agree. A ninth row from the wrong adapter invalidates the binding.
    assert!(rows.try_push(a.create(9)).is_ok());
    assert!(CounterCyclicDispatch::add(&mut rows, cycle).is_none());
    assert_eq!(rows.read(8), 10);
    drop(rows);
    assert_eq!(DROPS.load(Ordering::Relaxed), 9);
}
