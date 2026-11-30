//! Ordinary object ownership and destruction with a reusable provider allocation.
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};

#[traitport::interface(id = "test.cached-account", version = 1)]
trait Account {
    fn open(seed: usize) -> Self;
    fn increment(&mut self) -> usize;
    fn address(&self) -> usize;
}

#[repr(align(64))]
struct Ledger {
    counter: Rc<Cell<usize>>,
}
impl Account for Ledger {
    fn open(seed: usize) -> Self {
        Self {
            counter: Rc::new(Cell::new(seed)),
        }
    }
    fn increment(&mut self) -> usize {
        self.counter.set(self.counter.get().wrapping_add(1));
        self.counter.get()
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
static DROPS: AtomicUsize = AtomicUsize::new(0);
impl Drop for Ledger {
    fn drop(&mut self) {
        if self.counter.get() == usize::MAX {
            let root = traitport_root_v1();
            let module = AccountModule::bind(unsafe { root.module() }).unwrap();
            let mut nested = module.open(5);
            assert_ne!(nested.address(), self.address());
            assert_eq!(nested.increment(), 6);
        }
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

const LIMIT: usize = std::mem::size_of::<Ledger>();
traitport::export!(cached_overflow(LIMIT); AccountModule => Ledger);

#[test]
fn reuse_follows_complete_business_destruction() {
    let start = DROPS.load(Ordering::Relaxed);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let root = traitport_root_v1();
                let module = AccountModule::bind(unsafe { root.module() }).unwrap();
                let mut first = module.open(7);
                let address = first.address();
                assert_eq!(address % 64, 0);
                let second = module.open(9);
                assert_ne!(address, second.address());
                assert_eq!(first.increment(), 8);
                drop(first);
                let mut again = module.open(100);
                assert_eq!(again.address(), address);
                assert_eq!(again.increment(), 101);
                drop((again, second));
                drop(module.open(usize::MAX));
            });
        }
    });
    // Registered first, this callback runs after the provider's allocation cache has been destroyed.
    struct LateUse;
    impl Drop for LateUse {
        fn drop(&mut self) {
            let root = traitport_root_v1();
            let module = AccountModule::bind(unsafe { root.module() }).unwrap();
            let mut object = module.open(18);
            assert_eq!(object.increment(), 19);
        }
    }
    std::thread_local!(
        static LATE: LateUse = const { LateUse };
    );
    std::thread::spawn(|| {
        LATE.with(|_| {});
        let root = traitport_root_v1();
        let module = AccountModule::bind(unsafe { root.module() }).unwrap();
        drop(module.open(7));
    })
    .join()
    .unwrap();
    let root = traitport_root_v1();
    let module = AccountModule::bind(unsafe { root.module() }).unwrap();
    let mut accounts = AccountCollection::from(module);
    for i in 0..31 {
        assert_eq!(accounts.open(i), i);
    }
    assert_eq!(accounts.increment(9), 10);
    drop(accounts);
    assert_eq!(DROPS.load(Ordering::Relaxed) - start, 4 * 5 + 2 + 31);
}
