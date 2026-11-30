//! Existing heap and ordinary clients select their respective tables from the same image.
use std::sync::atomic::{AtomicUsize, Ordering};

#[traitport::interface(id = "tests.cached-word", version = 1)]
trait Counter {
    fn open(value: usize) -> Self;
    fn address(&self) -> usize;
    fn add(&mut self, n: usize) -> usize;
}

static DROPS: AtomicUsize = AtomicUsize::new(0);
struct Word(usize);
impl Counter for Word {
    fn open(value: usize) -> Self {
        Self(value)
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
    fn add(&mut self, n: usize) -> usize {
        self.0 += n;
        self.0
    }
}
impl Drop for Word {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}
#[traitport::interface(id = "tests.cached-marker", version = 1)]
trait Marker {
    fn open() -> Self;
    fn address(&self) -> usize;
}
#[repr(align(1024))]
struct Empty;
impl Marker for Empty {
    fn open() -> Self {
        Self
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
traitport::export!(buffered, packed, cached_heap(size_of::<Word>()), transient;
    CounterModule => Word, MarkerModule => Empty);

#[test]
fn live_heap_handles_keep_ownership_while_freed_words_are_reused() {
    let root = traitport_root_v1();
    let image = unsafe { root.module() };
    assert!(CounterTransient::try_from(image).is_ok());
    assert!(CounterBufferedModule::<1>::try_from(image).is_ok());
    assert!(CounterPackedModule::try_from(image).is_ok());
    let empty = MarkerHeapModule::try_from(image).unwrap().open();
    assert_eq!(empty.address() % 1024, 0);
    let heap = CounterHeapModule::try_from(image).unwrap();
    let ordinary = CounterModule::bind(image).unwrap();
    let mut a = heap.open(10);
    let mut b = heap.open(12);
    let p = a.address();
    assert_ne!(p, b.address());
    assert_eq!(a.add(8), 18);
    drop(a);
    let a = heap.open(22);
    assert_eq!(a.address(), p);
    let mut moved = vec![a];
    assert_eq!(moved[0].address(), p);
    assert_eq!(moved[0].add(7), 29);
    assert_eq!(b.add(2), 14);
    let mut ordinary = ordinary.open(6);
    assert_eq!(ordinary.add(12), 18);
    drop((moved, b, ordinary));
    assert_eq!(DROPS.load(Ordering::Relaxed), 4);
}
