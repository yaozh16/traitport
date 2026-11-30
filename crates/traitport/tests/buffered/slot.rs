//! Exercise aligned storage reuse, destruction during unwinding and zero-sized states.
use std::sync::atomic::{AtomicUsize, Ordering};

#[traitport::interface(id = "test.reusable-slot", version = 1)]
trait Entry {
    fn start(seed: usize) -> Self;
    fn address(&self) -> usize;
    fn next(&mut self) -> usize;
}

#[repr(align(128))]
struct Aligned(usize);
#[repr(align(256))]
struct Empty;
static DROPS: AtomicUsize = AtomicUsize::new(0);
static EMPTY_DROPS: AtomicUsize = AtomicUsize::new(0);
impl Entry for Aligned {
    fn start(seed: usize) -> Self {
        Self(seed)
    }
    fn address(&self) -> usize {
        self as *const Self as usize
    }
    fn next(&mut self) -> usize {
        self.0 += 1;
        self.0
    }
}
impl Drop for Aligned {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}
impl Entry for Empty {
    fn start(_: usize) -> Self {
        Self
    }
    fn address(&self) -> usize {
        self as *const Self as usize
    }
    fn next(&mut self) -> usize {
        0
    }
}
impl Drop for Empty {
    fn drop(&mut self) {
        EMPTY_DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn aligned_slot_drops_before_reuse_even_if_the_host_unwinds() {
    static TABLES: [traitport::__private::Export; 1] = [EntryModule::export_buffered::<Aligned>()];
    let root = traitport::Root::new(&TABLES);
    let mut slot = EntryBufferedLayout::try_from(unsafe { root.module() })
        .unwrap()
        .slot();
    let address = slot.start(4, |entry| {
        let mut next = entry.bind_next();
        assert_eq!((next(), next()), (5, 6));
        drop(next);
        entry.address()
    });
    assert_eq!(address % 128, 0);
    assert_eq!(DROPS.load(Ordering::Relaxed), 1);
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        slot.start(9, |_| panic!("host stopped early"));
    }));
    assert!(failed.is_err());
    assert_eq!(DROPS.load(Ordering::Relaxed), 2);
    slot.start(11, |entry| {
        assert_eq!(entry.address(), address);
        assert_eq!(entry.next(), 12);
    });
    drop(slot);
    assert_eq!(DROPS.load(Ordering::Relaxed), 3);
}

#[test]
fn zero_sized_overaligned_object_has_an_aligned_address_and_is_destroyed() {
    static TABLES: [traitport::__private::Export; 1] = [EntryModule::export_buffered::<Empty>()];
    let root = traitport::Root::new(&TABLES);
    let mut slot = EntryBufferedLayout::try_from(unsafe { root.module() })
        .unwrap()
        .slot();
    slot.start(0, |entry| assert_eq!(entry.address() % 256, 0));
    assert_eq!(EMPTY_DROPS.load(Ordering::Relaxed), 1);
}
