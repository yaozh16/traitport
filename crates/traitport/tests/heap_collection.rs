//! Heap collections retain each original pointer, table and destructor across growth.
use traitport::ObjectStore;
use std::cell::RefCell;

#[traitport::interface(id = "test.heap-index", version = 1)]
trait Counter {
    fn create(value: usize) -> Self;
    fn read(&self) -> usize;
    fn add(&mut self, amount: usize);
    fn address(&self) -> usize;
}

thread_local! {
    static DESTROYED: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

struct Balance(usize);
struct Empty<const ID: usize>;

impl Counter for Balance {
    fn create(value: usize) -> Self {
        Self(value)
    }
    fn read(&self) -> usize {
        self.0
    }
    fn add(&mut self, amount: usize) {
        self.0 += amount;
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
impl<const ID: usize> Counter for Empty<ID> {
    fn create(_: usize) -> Self {
        Self
    }
    fn read(&self) -> usize {
        ID
    }
    fn add(&mut self, _: usize) {}
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
impl Drop for Balance {
    fn drop(&mut self) {
        DESTROYED.with_borrow_mut(|v| v.push(self.0));
    }
}
impl<const ID: usize> Drop for Empty<ID> {
    fn drop(&mut self) {
        DESTROYED.with_borrow_mut(|v| v.push(ID));
    }
}
fn origin<T: Counter + 'static>() -> traitport::Root {
    traitport::Root::new(const { &[CounterModule::export_heap::<T>()] })
}

#[test]
fn binds_methods_to_the_registered_origins_and_rebinds_after_growth() {
    let roots = [
        origin::<Empty<7>>(),
        origin::<Balance>(),
        origin::<Empty<3>>(),
    ];
    let modules = roots
        .each_ref()
        .map(|r| CounterHeapModule::try_from(unsafe { r.module() }).unwrap());
    let mut rows = CounterHeapCollection::<u16>::with_capacity(0);
    {
        let read = rows.bind_read();
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read(0))).is_err());
    }
    for (i, id) in [2, 1, 0, 2, 1].into_iter().enumerate() {
        assert!(rows.try_push(modules[id].create(i)).is_ok());
    }
    {
        let mut add = rows.bind_add();
        add(1, 100);
        add(0, 999);
        add(4, 25);
    }
    {
        let read = rows.bind_read();
        let address = rows.bind_address();
        assert_eq!(address(0), address(2));
        assert_eq!([read(2), read(4), read(0), read(1)], [7, 29, 3, 101]);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read(5))).is_err());
    }
    assert!(rows.try_push(modules[0].create(42)).is_ok());
    assert_eq!(rows.bind_read()(5), 7);
    drop(rows);
    DESTROYED.with_borrow_mut(|v| assert_eq!(std::mem::take(v), [3, 101, 7, 3, 29, 7]));
}

#[test]
fn keeps_addresses_and_destroys_even_equal_pointers_through_each_origin() {
    let roots = [
        origin::<Empty<3>>(),
        origin::<Balance>(),
        origin::<Empty<7>>(),
    ];
    let providers = roots
        .each_ref()
        .map(|r| CounterHeapModule::try_from(unsafe { r.module() }).unwrap());
    let mut rows = CounterHeapCollection::<u8>::with_capacity(0);
    assert!(rows.is_empty());
    let order = [2, 2, 0, 1, 0, 1, 2, 0];
    let mut addresses = Vec::new();
    for (i, &origin) in order.iter().enumerate() {
        let owner = providers[origin].create(i);
        addresses.push(owner.address());
        assert_eq!(rows.try_push(owner).ok(), Some(i));
    }
    let mut moved = Box::new(rows);
    let mut expected_drops = Vec::new();
    for (i, origin) in order.into_iter().enumerate() {
        assert_eq!(moved.address(i), addresses[i]);
        moved.add(i, 100);
        let expected = [3, i + 100, 7][origin];
        assert_eq!(moved.read(i), expected);
        expected_drops.push(expected);
    }
    assert_eq!(addresses[0], addresses[2]);
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| moved.read(order.len()))).is_err()
    );
    drop(moved);
    DESTROYED.with_borrow_mut(|v| assert_eq!(std::mem::take(v), expected_drops));
}

#[test]
fn returns_the_owner_when_a_new_origin_exceeds_the_index_width() {
    // These immovable C tables model 257 providers exporting the same functions.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Table {
        destroy: unsafe extern "C" fn(*mut ()),
        create: unsafe extern "C" fn(usize) -> *mut (),
        read: unsafe extern "C" fn(*mut ()) -> usize,
        add: unsafe extern "C" fn(*mut (), usize),
        address: unsafe extern "C" fn(*mut ()) -> usize,
    }
    unsafe extern "C" fn create(v: usize) -> *mut () {
        Box::into_raw(Box::new(Balance(v))).cast()
    }
    unsafe extern "C" fn destroy(p: *mut ()) {
        drop(unsafe { Box::from_raw(p.cast::<Balance>()) });
    }
    unsafe extern "C" fn read(p: *mut ()) -> usize {
        unsafe { (*p.cast::<Balance>()).0 }
    }
    unsafe extern "C" fn add(p: *mut (), n: usize) {
        unsafe { (*p.cast::<Balance>()).0 += n };
    }
    unsafe extern "C" fn address(p: *mut ()) -> usize {
        p.addr()
    }
    static TABLES: [Table; 257] = [Table {
        destroy,
        create,
        read,
        add,
        address,
    }; 257];
    const DESCRIPTION: &str = "test.heap-index@1|new:create(usize)>|&:read()>usize|&mut:add(usize)>|&:address()>usize|traitport.heap@1";
    static EXPORTS: [[traitport::__private::Export; 1]; 257] = {
        const fn export(i: usize) -> traitport::__private::Export {
            unsafe {
                traitport::__private::Export::new(DESCRIPTION, (&TABLES[i] as *const Table).cast())
            }
        }
        let mut entries = [const { [export(0)] }; 257];
        let mut i = 0;
        while i < entries.len() {
            entries[i] = [export(i)];
            i += 1;
        }
        entries
    };
    let roots: Vec<_> = EXPORTS.iter().map(|e| traitport::Root::new(e)).collect();
    let modules: Vec<_> = roots
        .iter()
        .map(|r| CounterHeapModule::try_from(unsafe { r.module() }).unwrap())
        .collect();
    let mut small = CounterHeapCollection::<u8>::with_capacity(0);
    for (i, m) in modules[..256].iter().enumerate() {
        assert_eq!(small.try_push(m.create(i)).ok(), Some(i));
    }
    let owner = modules[256].create(500);
    let original = owner.address();
    let mut rejected = small.try_push(owner).err().unwrap();
    assert_eq!(rejected.address(), original);
    rejected.add(7);
    assert_eq!(small.try_push(modules[91].create(300)).ok(), Some(256));
    assert_eq!(small.read(256), 300);
    let mut large = CounterHeapCollection::<u16>::with_capacity(257);
    for m in &modules[..256] {
        assert!(large.try_push(m.create(10)).is_ok());
    }
    assert_eq!(large.try_push(rejected).ok(), Some(256));
    assert_eq!((large.address(256), large.read(256)), (original, 507));
    drop((small, large));
    DESTROYED.with_borrow_mut(|v| {
        let values = std::mem::take(v);
        assert_eq!(values.len(), 514);
        assert_eq!(values.iter().filter(|&&v| v == 507).count(), 1);
    });
}
