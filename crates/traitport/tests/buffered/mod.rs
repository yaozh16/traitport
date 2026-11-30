//! Buffered owners preserve movable state, Cell access, alignment fallback and table origins.
mod capacity;
mod cycle;
mod names;
mod owned;
mod pooled;
mod slot;
mod tagged;
use std::{
    cell::Cell,
    sync::atomic::{AtomicUsize, Ordering},
};
#[traitport::interface(id = "test.buffered", version = 1)]
trait Record {
    fn create(seed: u64, values: &[u64]) -> Self;
    fn append(&mut self, values: &[u64; 3]);
    fn total(&self) -> u64;
    fn tick(&self) -> u64;
    fn address(&self) -> usize;
}
struct State {
    values: Vec<u64>,
    ticks: Cell<u64>,
}
#[repr(align(128))]
struct Aligned(State);
static DROPS: AtomicUsize = AtomicUsize::new(0);
impl Record for State {
    fn create(seed: u64, values: &[u64]) -> Self {
        let mut owned = vec![seed];
        owned.extend_from_slice(values);
        Self {
            values: owned,
            ticks: Cell::new(0),
        }
    }
    fn append(&mut self, values: &[u64; 3]) {
        self.values.extend_from_slice(values);
    }
    fn total(&self) -> u64 {
        self.values.iter().sum()
    }
    fn tick(&self) -> u64 {
        self.ticks.set(self.ticks.get() + 1);
        self.ticks.get()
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
impl Record for Aligned {
    fn create(seed: u64, values: &[u64]) -> Self {
        Self(State::create(seed, values))
    }
    fn append(&mut self, values: &[u64; 3]) {
        self.0.append(values)
    }
    fn total(&self) -> u64 {
        self.0.total()
    }
    fn tick(&self) -> u64 {
        self.0.tick()
    }
    fn address(&self) -> usize {
        self as *const Self as usize
    }
}
fn inside<const N: usize>(object: &RecordBufferedObject<'_, N>) -> bool {
    let begin = object as *const _ as usize;
    (begin..begin + std::mem::size_of_val(object)).contains(&object.address())
}
fn exercise<const N: usize>(root: &traitport::Root, inline: bool) {
    // These roots name immutable tables in the permanently linked test image.
    let module = RecordBufferedModule::<N>::try_from(unsafe { root.module() }).unwrap();
    let mut objects = Vec::with_capacity(1);
    for i in 0..257 {
        objects.push(module.create(i, &[2, 3]));
    }
    // Growth repeatedly moves inline states; every owner must still point into itself.
    for (i, object) in objects.iter_mut().enumerate() {
        assert_eq!(inside(object), inline);
        assert_eq!(object.total(), i as u64 + 5);
        object.bind_append()(&[7, 11, 13]);
        assert_eq!(module.bind_total(object).unwrap()(), i as u64 + 36);
        let tick = object.bind_tick();
        assert_eq!(tick(), 1);
        assert_eq!(tick(), 2);
    }
}
#[test]
fn moves_and_fallback_preserve_private_state_and_destruction() {
    static NORMAL: [traitport::__private::Export; 1] = [RecordModule::export_buffered::<State>()];
    static ALIGNED: [traitport::__private::Export; 1] = [RecordModule::export_buffered::<Aligned>()];
    let normal = traitport::Root::new(&NORMAL);
    let aligned = traitport::Root::new(&ALIGNED);
    let before = DROPS.load(Ordering::Relaxed);
    exercise::<8>(&normal, true);
    exercise::<4>(&normal, true);
    exercise::<2>(&normal, false);
    exercise::<0>(&normal, false);
    exercise::<32>(&aligned, false);
    assert_eq!(DROPS.load(Ordering::Relaxed) - before, 5 * 257);
    let a = RecordBufferedModule::<8>::try_from(unsafe { normal.module() }).unwrap();
    let b = RecordBufferedModule::<8>::try_from(unsafe { aligned.module() }).unwrap();
    let mut objects = vec![a.create(10, &[]), b.create(20, &[])];
    assert!(a.bind_total(&objects[1]).is_none());
    assert!(b.bind_append(&mut objects[0]).is_none());
    assert_eq!(objects[1].address() % 128, 0);
    a.bind_append(&mut objects[0]).unwrap()(&[1, 2, 3]);
    assert_eq!(objects[0].total(), 16);
    assert_eq!(objects[1].total(), 20);
    drop(objects);
    assert_eq!(DROPS.load(Ordering::Relaxed) - before, 5 * 257 + 2);
    let mut collection = RecordBufferedCollection::<8>::with_capacity(0);
    assert!(collection.is_empty());
    for i in 0..257 {
        let module = if i % 2 == 0 { a } else { b };
        assert_eq!(collection.push(module.create(i, &[2, 3])), i as usize);
    }
    assert_eq!(collection.len(), 257);
    for i in 0..257 {
        collection.append(i, &[7, 11, 13]);
        assert_eq!(collection.total(i), i as u64 + 36);
        assert_eq!(collection.tick(i), 1);
        assert_eq!(collection.tick(i), 2);
        if i % 2 == 1 {
            assert_eq!(collection.address(i) % 128, 0);
        }
    }
    // Invalid indices must panic before a provider sees any state pointer.
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| collection.total(257))).is_err()
    );
    drop(collection);
    assert_eq!(DROPS.load(Ordering::Relaxed) - before, 6 * 257 + 2);
    let mut tagged = RecordTaggedCollection::<8>::with_capacity(0);
    assert!(tagged.is_empty());
    assert!(RecordTaggedDispatch::total(&tagged, traitport::origins![]).is_some());
    for i in 0..257 {
        let module = if i % 2 == 0 { a } else { b };
        assert_eq!(
            tagged
                .try_push(module.create(i, &[2, 3]))
                .unwrap_or_else(|_| panic!("registry full")),
            i as usize
        );
    }
    for i in 0..257 {
        tagged.append(i, &[7, 11, 13]);
        assert_eq!(tagged.total(i), i as u64 + 36);
        assert_eq!(tagged.tick(i), 1);
        assert_eq!(tagged.tick(i), 2);
        if i % 2 == 1 {
            assert_eq!(tagged.address(i) % 128, 0);
        }
    }
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tagged.total(257))).is_err());
    assert!(RecordTaggedDispatch::total(&tagged, traitport::origins![a]).is_none());
    {
        // The first list reuses the row tags. The second translates them to a different order.
        let total = RecordTaggedDispatch::total(&tagged, traitport::origins![a, b]).unwrap();
        let address = RecordTaggedDispatch::address(&tagged, traitport::origins![b, b, a]).unwrap();
        for i in 0..257 {
            assert_eq!(total(i), i as u64 + 36);
            assert_eq!(address(i), tagged.address(i));
        }
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| total(257))).is_err());
    }
    {
        let mut append =
            RecordTaggedDispatch::append(&mut tagged, traitport::origins![b, a]).unwrap();
        append(0, &[9, 8, 7]);
        append(1, &[4, 5, 6]);
    }
    assert_eq!((tagged.total(0), tagged.total(1)), (60, 52));
    drop(tagged);
    assert_eq!(DROPS.load(Ordering::Relaxed) - before, 7 * 257 + 2);
    owned::check_moves(a, b);
}

#[traitport::interface(id = "test.buffered-zero", version = 1)]
trait Empty {
    fn create() -> Self;
    fn value(&self) -> u64;
}
struct Zero;
static ZERO_DROPS: AtomicUsize = AtomicUsize::new(0);
impl Empty for Zero {
    fn create() -> Self {
        Self
    }
    fn value(&self) -> u64 {
        19
    }
}
impl Drop for Zero {
    fn drop(&mut self) {
        ZERO_DROPS.fetch_add(1, Ordering::Relaxed);
    }
}
#[test]
fn zero_word_capacity_still_supports_zero_sized_state() {
    static EXPORTS: [traitport::__private::Export; 1] = [EmptyModule::export_buffered::<Zero>()];
    let root = traitport::Root::new(&EXPORTS);
    let module = EmptyBufferedModule::<0>::try_from(unsafe { root.module() }).unwrap();
    let object = module.create();
    assert_eq!(object.value(), 19);
    drop(object);
    assert_eq!(ZERO_DROPS.load(Ordering::Relaxed), 1);
    let mut collection = EmptyBufferedCollection::<0>::with_capacity(0);
    for i in 0..33 {
        assert_eq!(collection.push(module.create()), i);
    }
    for i in 0..33 {
        assert_eq!(collection.value(i), 19);
    }
    drop(collection);
    assert_eq!(ZERO_DROPS.load(Ordering::Relaxed), 34);
    let mut tagged = EmptyTaggedCollection::<0>::with_capacity(0);
    for i in 0..33 {
        assert_eq!(
            tagged
                .try_push(module.create())
                .unwrap_or_else(|_| panic!("registry full")),
            i
        );
    }
    for i in 0..33 {
        assert_eq!(tagged.value(i), 19);
    }
    drop(tagged);
    assert_eq!(ZERO_DROPS.load(Ordering::Relaxed), 67);
}
