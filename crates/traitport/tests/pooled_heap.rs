//! Independent heap handles share storage in their originating plugin.
use traitport::interface;
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

#[interface(id = "tests.pooled-heap", version = 1)]
trait Item {
    fn open(value: usize) -> Self;
    fn address(&self) -> usize;
    fn increment(&mut self) -> usize;
}

// A provider may itself be named Pooled and contain thread-bound resources.
#[repr(align(128))]
struct Pooled {
    count: Rc<Cell<usize>>,
}
static DROPS: AtomicUsize = AtomicUsize::new(0);
impl Item for Pooled {
    fn open(value: usize) -> Self {
        Self {
            count: Rc::new(Cell::new(value)),
        }
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
    fn increment(&mut self) -> usize {
        let next = self.count.get() + 1;
        self.count.set(next);
        next
    }
}
impl Drop for Pooled {
    fn drop(&mut self) {
        // Create and destroy another object through the same pool during this destructor.
        if self.count.get() == usize::MAX {
            let root = traitport_root_v1();
            let module = ItemHeapModule::try_from(unsafe { root.module() }).unwrap();
            drop(module.open(7));
        }
        DROPS.fetch_add(1, Relaxed);
    }
}
#[interface(id = "tests.pooled-heap-zst", version = 1)]
trait Marker {
    fn create() -> Self;
    fn address(&self) -> usize;
}
#[repr(align(1024))]
struct Tag;
impl Marker for Tag {
    fn create() -> Self {
        Self
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
static TAG_DROPS: AtomicUsize = AtomicUsize::new(0);
impl Drop for Tag {
    fn drop(&mut self) {
        TAG_DROPS.fetch_add(1, Relaxed);
    }
}
#[interface(id = "tests.pooled-heap-large", version = 1)]
trait Message {
    fn open(v: u8) -> Self;
    fn change(&mut self) -> u8;
}
struct Large([u8; 24 * 1024]);
impl Message for Large {
    fn open(v: u8) -> Self {
        Self([v; 24 * 1024])
    }
    fn change(&mut self) -> u8 {
        let i = self.0.len() - 1;
        self.0[i] += 1;
        self.0[i]
    }
}

traitport::export!(buffered, packed, pooled_heap, transient; ItemModule => Pooled, MarkerModule=>Tag, MessageModule=>Large);

#[test]
fn independently_owned_objects_reuse_slots_and_keep_live_addresses() {
    let root = traitport_root_v1();
    let from = unsafe { root.module() };
    assert!(ItemPackedModule::try_from(from).is_ok());
    assert!(ItemBufferedModule::<1>::try_from(from).is_ok());
    assert!(ItemTransient::try_from(from).is_ok());
    let module = ItemHeapModule::try_from(from).unwrap();
    let mut first = module.open(4);
    let addr = first.address();
    let second = module.open(100);
    let spare = second.address();
    drop(second);
    let again = module.open(15);
    assert_eq!(spare, again.address());
    let mut others: Vec<_> = (0..1300).map(|v| module.open(v)).collect();
    while others.len() > 2 {
        let i = others.len() / 2;
        drop(others.swap_remove(i));
    }
    assert_eq!(first.address(), addr);
    assert_eq!(addr % 128, 0);
    assert_eq!(first.increment(), 5);
    let count = std::thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    let r = traitport_root_v1();
                    let m = ItemHeapModule::try_from(unsafe { r.module() }).unwrap();
                    let mut v: Vec<_> = (0..137).map(|x| m.open(x)).collect();
                    v.iter_mut().map(|v| v.increment()).sum::<usize>()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .sum::<usize>()
    });
    assert_eq!(count, 4 * 137 * 138 / 2);
    drop((others, first, again, module.open(usize::MAX)));
    assert_eq!(DROPS.load(Relaxed), 1300 + 3 + 4 * 137 + 2);
    let ordinary = ItemModule::bind(from).unwrap();
    assert_eq!(ordinary.open(17).increment(), 18);
    let tag = MarkerHeapModule::try_from(from).unwrap().create();
    assert_ne!(tag.address(), 0);
    assert_eq!(tag.address() % 1024, 0);
    drop(tag);
    assert_eq!(TAG_DROPS.load(Relaxed), 1);
    let mut large = MessageHeapModule::try_from(from).unwrap().open(41);
    assert_eq!(large.change(), 42);
}

// A plugin's extension methods on the lock guard must never choose an allocation policy.
#[allow(dead_code)]
trait GuardMethods<T> {
    fn store(&mut self, _: T) -> *mut T {
        panic!("extension method called")
    }
    fn release(&mut self, _: *mut T) {
        panic!("extension method called");
    }
}
impl<T> GuardMethods<T> for std::sync::MutexGuard<'_, traitport::__private::HeapPool<T>> {}
