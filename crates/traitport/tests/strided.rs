//! Fixed-capacity collections accept fitting origins and preserve each initialized state's address.
use std::cell::{Cell, RefCell};

#[traitport::interface(id = "test.strided", version = 1)]
trait Account {
    fn open(id: u64) -> Self;
    fn total(&self) -> u64;
    fn add(&mut self, amount: u64);
    fn address(&self) -> usize;
}

thread_local! {
    static OPENED: Cell<usize> = const { Cell::new(0) };
    static CLOSED: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

struct Balance<T> {
    id: u64,
    total: u64,
    _private: T,
}
impl<T: Default> Account for Balance<T> {
    fn open(id: u64) -> Self {
        OPENED.set(OPENED.get() + 1);
        Self {
            id,
            total: id,
            _private: T::default(),
        }
    }
    fn total(&self) -> u64 {
        self.total
    }
    fn add(&mut self, amount: u64) {
        self.total += amount;
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
impl<T> Drop for Balance<T> {
    fn drop(&mut self) {
        CLOSED.with_borrow_mut(|v| v.push(self.id));
    }
}

#[repr(align(256))]
struct Empty;
impl Account for Empty {
    fn open(_: u64) -> Self {
        OPENED.set(OPENED.get() + 1);
        Self
    }
    fn total(&self) -> u64 {
        0
    }
    fn add(&mut self, _: u64) {}
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
impl Drop for Empty {
    fn drop(&mut self) {
        CLOSED.with_borrow_mut(|v| v.push(u64::MAX));
    }
}

fn origin<T: Account + 'static>() -> traitport::Root {
    traitport::Root::new(const { &[AccountModule::export_buffered::<T>()] })
}

#[test]
fn stable_addresses_and_origin_destructors_survive_moving_the_collection() {
    let roots = [
        origin::<Balance<u128>>(),
        origin::<Balance<()>>(),
        origin::<Balance<[u64; 16]>>(),
        origin::<Empty>(),
    ];
    let [credit, small, large, empty] = roots
        .each_ref()
        .map(|root| AccountBufferedLayout::try_from(unsafe { root.module() }).unwrap());

    let mut rows = AccountBufferedLayout::strided(3, &[credit]);
    assert_eq!(rows.open(credit, 27), Some(0));
    let address = rows.address(0);
    assert_eq!(address % align_of::<Balance<u128>>(), 0);
    assert_eq!(rows.open(large, 1), None);
    assert_eq!(rows.open(empty, 2), None);
    // A later provider fits the geometry even though it did not supply a sizing layout.
    assert_eq!(rows.open(small, 18), Some(1));
    let mut moved = Box::new(rows);
    assert_eq!(moved.open(credit, 42), Some(2));
    assert_eq!(moved.open(small, 9), None);
    assert_eq!(OPENED.get(), 3);
    assert_eq!(moved.address(0), address);
    assert_eq!(moved.address(2) - address, 2 * size_of::<Balance<u128>>());
    moved.add(0, 19);
    assert_eq!((moved.total(0), moved.total(1)), (46, 18));
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| moved.address(3))).is_err());
    drop(moved);
    CLOSED.with_borrow_mut(|v| assert_eq!(std::mem::take(v), [27, 18, 42]));

    // Zero-byte objects still require their actual alignment and one destructor per row.
    let mut zeros = AccountBufferedLayout::strided(4, &[empty]);
    assert_eq!(zeros.open(empty, 0), Some(0));
    assert_eq!(zeros.open(small, 5), None);
    assert_eq!(zeros.open(empty, 0), Some(1));
    assert_eq!(zeros.address(0) % 256, 0);
    assert_eq!(zeros.address(1) % 256, 0);
    drop(zeros);
    CLOSED.with_borrow_mut(|v| assert_eq!(std::mem::take(v), [u64::MAX; 2]));
    assert_eq!(
        AccountBufferedLayout::strided(0, &[small]).open(small, 8),
        None
    );
    assert_eq!(AccountBufferedLayout::strided(1, &[]).open(small, 8), None);
    assert_eq!(OPENED.get(), 5);
    assert!(
        std::panic::catch_unwind(|| AccountBufferedLayout::strided(usize::MAX, &[credit])).is_err()
    );
}

#[test]
fn indexed_slots_use_the_origin_that_initialized_each_address() {
    let roots = [
        origin::<Balance<u128>>(),
        origin::<Balance<()>>(),
        origin::<Empty>(),
    ];
    let [credit, small, empty] = roots
        .each_ref()
        .map(|root| AccountBufferedLayout::try_from(unsafe { root.module() }).unwrap());
    let mut rows = AccountBufferedLayout::indexed_strided::<u8>(3, &[credit]);
    assert_eq!(rows.open(small, 11), Some(0));
    assert_eq!(rows.open(empty, 9), None);
    assert_eq!(rows.open(credit, 24), Some(1));
    let first = rows.address(0);
    let mut moved = Box::new(rows);
    assert_eq!(moved.open(small, 5), Some(2));
    assert_eq!(moved.open(credit, 77), None);
    assert_eq!(moved.address(0), first);
    assert_eq!(moved.address(1) - first, size_of::<Balance<u128>>());
    moved.add(1, 10);
    assert_eq!((moved.total(1), moved.total(2)), (34, 5));
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| moved.total(3))).is_err());
    drop(moved);
    CLOSED.with_borrow_mut(|v| assert_eq!(std::mem::take(v), [11, 24, 5]));

    let mut zeros = AccountBufferedLayout::indexed_strided::<u16>(2, &[empty]);
    assert_eq!(zeros.open(empty, 1), Some(0));
    assert_eq!(zeros.open(empty, 2), Some(1));
    assert_eq!(zeros.address(0), zeros.address(1));
    assert_eq!(zeros.address(0) % 256, 0);
    drop(zeros);
    CLOSED.with_borrow_mut(|v| assert_eq!(std::mem::take(v), [u64::MAX; 2]));
    assert_eq!(OPENED.get(), 5);
}
