//! Packed providers preserve layout, indices, private allocations and origin destruction.
use std::sync::atomic::{AtomicUsize, Ordering};
#[traitport::interface(id = "test.packed", version = 1)]
trait Record {
    fn create(seed: u64, values: &[u64]) -> Self;
    fn add(&mut self, values: &[u64; 3]);
    fn total(&self) -> u64;
    fn address(&self) -> usize;
}
#[repr(align(128))]
struct State {
    values: Vec<u64>,
}
static DROPS: AtomicUsize = AtomicUsize::new(0);
impl Record for State {
    fn create(seed: u64, values: &[u64]) -> Self {
        let mut owned = vec![seed];
        owned.extend_from_slice(values);
        Self { values: owned }
    }
    fn add(&mut self, values: &[u64; 3]) {
        self.values.extend_from_slice(values);
    }
    fn total(&self) -> u64 {
        self.values.iter().sum()
    }
    fn address(&self) -> usize {
        self as *const Self as usize
    }
}
impl Drop for State {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}
traitport::export!(packed; RecordModule => State);

#[test]
fn private_vectors_grow_without_changing_indices_or_destruction() {
    let root = traitport_root_v1();
    // The test's code and tables remain linked for the entire process.
    let module = RecordPackedModule::try_from(unsafe { root.module() }).unwrap();
    let before = DROPS.load(Ordering::Relaxed);
    {
        let mut records = module.collection(1);
        for i in 0..257 {
            assert_eq!(records.create(i, &[2, 3]), i as usize);
        }
        for i in 0..257 {
            let index = i as usize;
            assert_eq!(records.total(index), i + 5);
            assert_eq!(records.address(index) % 128, 0);
            if index > 0 {
                assert_eq!(
                    records.address(index) - records.address(index - 1),
                    std::mem::size_of::<State>()
                );
            }
            records.add(index, &[7, 11, 13]);
            assert_eq!(records.total(index), i + 36);
        }
        assert_eq!(DROPS.load(Ordering::Relaxed), before);
    }
    assert_eq!(DROPS.load(Ordering::Relaxed) - before, 257);
    drop(module.collection(0));
    assert_eq!(DROPS.load(Ordering::Relaxed) - before, 257);
}

#[traitport::interface(id = "test.packed-zero", version = 1)]
trait Zero {
    fn create() -> Self;
    fn value(&self) -> u64;
}
struct Empty;
static ZERO_DROPS: AtomicUsize = AtomicUsize::new(0);
impl Zero for Empty {
    fn create() -> Self {
        Self
    }
    fn value(&self) -> u64 {
        19
    }
}
impl Drop for Empty {
    fn drop(&mut self) {
        ZERO_DROPS.fetch_add(1, Ordering::Relaxed);
    }
}
#[test]
fn zero_size_instances_still_drop_individually() {
    static EXPORTS: [traitport::__private::Export; 1] = [ZeroModule::export_packed::<Empty>()];
    let root = traitport::Root::new(&EXPORTS);
    let module = ZeroPackedModule::try_from(unsafe { root.module() }).unwrap();
    let before = ZERO_DROPS.load(Ordering::Relaxed);
    let mut collection = module.collection(0);
    for i in 0..33 {
        assert_eq!(collection.create(), i);
        assert_eq!(collection.value(i), 19);
    }
    drop(collection);
    assert_eq!(ZERO_DROPS.load(Ordering::Relaxed) - before, 33);
}
